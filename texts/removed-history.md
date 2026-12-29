<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

"Remove chat history" and leaving a chat now also delete the messages this app has stored. Closes #1927.

| Situation | Before | After |
|---|---|---|
| Remove the history of a chat | The messages stay in the local database | They are deleted, with their search rows |
| The other person writes again | The removed messages are back above the new one | Only the new message shows, as in Teams |
| The history was removed in another Teams client | The messages stay here | They are deleted here too, also with a personal account |
| Leave a chat | The messages stay in the local database | They are deleted. If you are added again, the chat loads anew |

- [x] No visible change: no view, dialog or text changed. The chat list and an open chat only stop showing removed messages, and the demo has no server that removes a history.

Affects: all

The time up to which the history was removed is kept (new table `cleared_history`), because the service goes on listing the old messages. The store takes no message up to that time. The chat list line and the jump to an old message, which do not read through the store, check it too.

One request changes its value: from the chat menu, the time sent to Teams was the computer's clock, because the menu takes the chat off the list first. It is now the last message plus one millisecond, as the code already meant it.

Source: the public scripts of Teams web. `precompiled-web-worker-inner~0-0e11d90a23a407df.worker.js` filters the messages of a chat by `clearHistoryTime` (`getTimeBasedFilter`, `getHiddenHistoryChainFilter`) and prunes its local copy when that time changed (`lastPrunedClearHistoryTime`).

Left out: cached pictures (not stored per chat, they go by age), the Activity list, reminders and drafts. The rows are deleted, but the file is not overwritten (`secure_delete`), so this is not protection against somebody who examines the disk. The issue's separate wish, deleting messages older than some age, is not part of this.

---

<details><summary>Problem</summary>

Choose "Remove chat history" in a chat. The chat leaves the list, but its messages stay in the local database. When the other person writes again, the chat comes back with every removed message above the new one, while Teams shows only the new one. After leaving a chat the messages stay as well.

</details>

<details><summary>Review</summary>

Two reviews by fresh Claude Code subagents that did not write the change: one for the sync and the callers, one for the store, the migration and the tests.

- From the chat menu the time was the computer's clock, so with a fast clock new messages would have been dropped: fixed, with a test.
- The chat list could show the text of a removed message after a call: fixed, with a test.
- A chat cleared in another client and not on the first page of the list stayed there, empty: fixed, with a test.
- An open chat did not notice that its messages went: fixed, with a test.
- A jump to a removed message opened an empty window: fixed, it says that the message was not found. With a test.
- Personal accounts did not follow a history removed in another client: fixed.
- All chats were cleared under one database lock: fixed, one lock per chat.
- A read already running while you leave a chat can store some messages again: not fixed, a short moment. The deletion now comes after the chat leaves the list, which makes it shorter.
- Deleted text stays in free pages of the database file: not fixed, named in the summary.

CodeRabbit on the open pull request, three rounds:

- A clear that fails halfway did not announce the chats already cleared: fixed.
- With a newer call the list kept the text of a removed message in its stored preview: fixed.
- Personal accounts saved the sync token before the clear, so a failed clear was not tried again: fixed.
- Paging back could end too early when an old message was changed later: fixed.
- When the database refuses the deletion after you left a chat, nothing tries it again: not fixed. A note to try again would go into the same database, which has just refused a write, so it would be lost in the same cases. The error is shown.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- sync_state store hide:: sidebar:: messages:: pages:: cleared history left_chat notes search chat_actions personal_sync hidden line_fill` (801 passed). Six new tests. The ones for the chat list line and the chat cleared in another client fail without their fix.

Not run: no real account, so no history was removed on the real service. No Windows or macOS build; the diff has no platform code.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
