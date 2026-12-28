<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

The button that returns a popped out chat to the main window no longer throws away an attached file or an edit that is not sent yet.

| A popped out chat holds | Before | After |
|---|---|---|
| Only text | The text comes along | The same |
| An attached file, a voice clip, an edit or a reply under a channel post | The window closes and it is gone | The window stays and says what to do first. The notice goes away once nothing is left |

![The chat window with an edit after a click on the button at the top right](https://raw.githubusercontent.com/krzkawa/rusty-teams-mac-x64/5ec6574b0775212050ef4b789e5a95466588e7fc/return-with-edit.png)

- [ ] No visible change:

Affects: all

Source: the app itself. Since #1887 a chat window that holds one of these stays open when its organization closes. I found no Teams page about this case.

---

<details><summary>Problem</summary>

Pop out a chat, attach a file or start to edit a message, and press the button that returns the chat to the main window. The window closes, and the file or the edit is gone without a word, because the stored draft holds only text and pictures. The user should not lose it by moving the chat.

</details>

<details><summary>Review</summary>

Three reviews by fresh Claude Code subagents that did not write the change: one for correctness, one for rules and wording, one after the first fixes.

- The first version kept the window but showed the chat in the main window too. Nothing said where the file was, and both windows edited one draft: changed, only the chat window stays in front and says why.
- The notice stayed after the file was removed or the edit was cancelled: fixed, it follows what the window still holds. With a test.
- The notice took the place of a failed sync and its Retry button: fixed, it has a line of its own.
- The German text used the informal form: fixed.
- No test that an unchanged draft is not written again: added.
- When the draft cannot be written, for example on a full disk, the window stays without a notice: not fixed, it is rare and nothing is lost.

The last fixes came after the third review and were not reviewed again.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- loaded_orgs draft popped unsent thread_pane locale i18n layout_guard` (all passed; layout_guard before the notice got its own line), and the button by hand with `--demo` and an open edit.

Not run: no real account. No Windows or macOS build; the diff has no platform code.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
