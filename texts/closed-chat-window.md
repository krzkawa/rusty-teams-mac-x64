<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

Closing a chat window that still holds an attached file no longer throws the file away at once. The window stays open the first time and says so. Closing it again discards the file.

| Close a popped-out chat that holds | Before | After |
|---|---|---|
| Only text | Saved as a draft, the window closes | The same |
| A file, a voice message, an edit or a reply under a channel post | Gone without a word | The window stays and says it is not sent yet. The second close discards it |

![The chat window after the first close: a bar under the title says that the file is not sent yet](https://raw.githubusercontent.com/krzkawa/rusty-teams-mac-x64/2c2cde2d45f7b7c01641af79327d5cbc8274b2d8/closed-chat-window.png)

- [ ] No visible change:

Affects: all

An open picture or video viewer closes on the first try, because it would cover the bar. Quitting the whole app is not part of this change.

Source: I have none for what Teams does here. This is the app's own protection against losing something, the same one that the button "return to the main window" got in #1896.

---

<details><summary>Problem</summary>

Pop a chat out, attach a file (or record a voice message, edit a message, or start a reply under a channel post) and close the window before sending. The text comes back as a draft, but everything a draft cannot hold is lost without a word, and the user finds out later or never. The window should say that something is not sent and only discard it when the user closes it again.

</details>

<details><summary>Review</summary>

Two reviews by fresh Claude Code subagents that did not write the change: one for correctness, one for the repository's rules and the texts.

- The bar was hidden under an open picture or video viewer: fixed, the viewer closes.
- In nine languages "close it" could mean the file instead of the window: fixed.
- No test that a new file is asked about again after the first one was removed: fixed.
- One assertion in the test could not fail: removed.
- Two close requests right after each other (a held Alt+F4), or a system that does not raise the window, can discard the file before the bar is seen: not fixed, rare.
- An edit or voice message that is just being sent, and an open edit without changes, also keep the window open the first time: not fixed, the return button does the same, and if the sending fails there would be nowhere to go back to.

The fixes were not reviewed again.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- loaded_orgs unsent popped locale i18n crate_layers viewer` (166 passed), and by hand with `--demo`: popped a chat out, put a file in, closed the window twice.

Not run: no real account. No Windows or macOS build; the diff has no platform code.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
