<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

A file you attached, or a voice message you recorded, now waits in its chat while you look into another one. Before, it was thrown away without a word.

| Attach a file, open another chat, come back | Before | After |
|---|---|---|
| The text | Still there | The same |
| The file | Gone, and its upload deleted | Still there. The upload goes on meanwhile |
| A recorded voice message | Gone | Still there |

![Back in the chat after a look into another one: the file, the text and the picture are there](https://raw.githubusercontent.com/krzkawa/rusty-teams-mac-x64/0f0d86d70a3a9b660beb6feda16d287273d30d8a/file-back.png)

- [ ] No visible change:

Affects: all

The files are kept until the app closes. The stored draft still has none, so they do not survive a restart, and a file without text does not show "Draft:" in the chat list.

Source: Teams web keeps the files with the draft. In its public script `precompiled-web-worker-inner~1-4359996969e19ddd.worker.js` a draft has the field `files: "[DraftFile!]"`, each with its upload status.

---

<details><summary>Problem</summary>

Attach a file to a message, open another chat to look something up, and come back before sending. The text is there, but the file is gone, and the app has deleted what it had uploaded. With a long upload or several files the user has to start over, or sends the message without noticing. It should wait there, as in Teams.

A recorded voice message was meant to wait (`unsent_voice`), but the box forgot its chat (`leave_conversation`) before the message was put aside, so it was lost too.

</details>

<details><summary>Review</summary>

Three reviews by fresh Claude Code subagents that did not write the change: one for correctness, one for the repository's rules, one of the version after their fixes.

- The first version worked only in the tests, because a real switch between chats clears the chat id first: fixed, with a test on the real switch. The same mistake lost voice messages: fixed.
- Other recipients in New chat deleted a file that waited in a chat: fixed, with a test.
- Files of a deleted chat would have held back the automatic restart for an update: fixed, with a test.
- Files and voice messages did not follow a chat that gets a new id: fixed, with a test.
- The restart for an update did not wait for a recorded voice message: fixed.
- The notice "not shared" was lost on the way: fixed.
- Two comments no longer matched: fixed.
- A file that is still being read from the disk is dropped as before: not fixed, it could turn out to be a picture for the text.
- More than ten attachments are possible when pictures from New chat meet waiting files: not fixed, rare.
- When New chat ends in a chat that has a draft and a new id at the same moment, its waiting files show only after leaving and coming back: not fixed, rare, nothing is lost.
- Schedule a message with text and a file, then open New chat and pick the same person before that is done: the file stays in the box although it is scheduled. Not fixed, rare, and the user sees it.

The last fixes came after the third review and were not reviewed again.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- composer:: unsent loaded_orgs voice schedul attachment popped` (all passed), and by hand with `--demo`: attached a file, opened another chat, came back.

Not run: no real account. No Windows or macOS build; the diff has no platform code.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
