<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

When a guest organization removes your account or refuses its sign-in, the chat windows you popped out of it now close with it. Text you typed there is saved as a draft first.

| A chat of the guest organization is in its own window, and the organization stops | Before | After |
|---|---|---|
| Nothing or only text is typed in it | The window stays open and gets no new messages | The text is saved as a draft, the window closes |
| It holds an attached file, a voice clip, an edit or a reply under a channel post | The window stays open | The window stays open, because no draft can hold these |
| You sign in to the organization again and pop the chat out | A second window of the same chat, both write one draft | One window, with your draft |

- [x] No visible change: no view looks different, a window closes. A picture cannot show that.

Affects: all

Source: the app itself. `forget_org_parts` in `shell.rs` already drops the rest of an organization that stops.

---

<details><summary>Problem</summary>

When you are a guest in an organization, pop out one of its chats, and the organization then removes you or its sign-in is refused, the app stops the organization but leaves the chat window open. The window looks alive, but no new message arrives in it. After you sign in again, popping out the same chat opens a second window, and the two windows overwrite each other's draft. The window should close together with its organization and keep what you typed.

</details>

<details><summary>Review</summary>

Three reviews by fresh Claude Code subagents that did not write the change: one for correctness, one for rules and wording, one after the fixes.

- A reply under a channel post, an attached file or an edit would be lost with the window: fixed, such a window stays open.
- Text in the thread beside the chat was not saved: fixed, with a test.
- A voice clip and an edit that is still being saved would be lost: fixed, with a test.
- Only the refused sign-in was tested, and the test did not check the text: fixed.
- The commit message said more than the change does: fixed.
- When a chat gets a new id that already has a window, one of the two windows is not tracked and would stay open: not fixed, it is older than this change.
- "Return to main window" on a window that stayed open drops the file or reply in it: not fixed, that button does the same in every chat window.

- From the review bot here: the window closed also when saving the draft failed: fixed. No test, the store has no way to fail on request.

The fixes for voice clips, edits and a failed save came after the third review and were not reviewed again.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- loaded_orgs pop_out popped unsent thread_pane voice_message` (all passed). The test for the closing windows fails without the fix.

Not run: no real account in a guest organization. No Windows or macOS build; the diff has no platform code.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
