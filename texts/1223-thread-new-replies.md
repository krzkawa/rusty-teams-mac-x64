<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

A message in a group chat that has a thread now shows "New" beside "N replies" when somebody answered in the thread since you last read the chat. Part of #1223, the point "an unread mark of its own for a thread".

| Situation | Before | After |
|---|---|---|
| Somebody else replies in a thread of a group chat | The chat is unread, but nothing in it says where | "New" beside "3 replies" |
| You open the thread | - | The mark goes away |
| The first unread message is a reply in a thread | The "New" line of the chat has no message to stand above | It stands above the next message that shows |

![New beside 3 replies](https://raw.githubusercontent.com/krzkawa/rusty-teams-mac-x64/1e1e7eed765d7cf9e37b3cca5975a9316020bd38/thread-new-replies.png)

- [ ] No visible change:

Affects: all

Source: the public scripts of Teams web (teams.cloud.microsoft, 2026-12-28) keep `hasUnreadReplyMessage` for each thread. Where Teams draws its mark I could not see, so the place beside "N replies" is our own choice. ADR 0110 says so.

---

<details><summary>Review</summary>

Two reviews by fresh Claude Code subagents that did not write the change: one for correctness, one for rules, tests and texts.

- A thread that was read became "New" again after a jump to an old message: fixed, with a test.
- The "New" line could land on a call notice or a deleted message: fixed.
- When the newest entry was a system event, unread replies counted as read: fixed.
- The mark looked different from the other "New" marks: fixed.
- Nothing tested that the line moves in the real view, and no layout check covered the mark: both added, the layout check in every language at 640 px.
- ADR 0110 named the wrong comparison and missed a consequence (each window keeps its own marks): fixed.
- A field name was outdated: renamed.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- rows:: read_state thread first_unread demo:: divider chat_read` and all of `layout_guard` (passed), and the chat by hand with `--demo`.

Not run: no chat with threads of a real account. No Windows or macOS build; the diff has no platform code.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
