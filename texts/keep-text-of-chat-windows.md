<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

Text you typed in a popped out chat is no longer lost when you close its window right away, and it shows up in the main window.

| What you do | Before | After |
|---|---|---|
| Type in a popped out chat and close the window within half a second | The last text is gone | It is saved as the draft |
| Type in a popped out chat and return it to a main window that shows the same chat | The main window shows an empty or old text until you open another chat | It shows your text |
| Have a chat open in both windows and switch between them | Each window keeps its own text | The window you switch to shows the newest text, unless you changed something there |

- [x] No visible change: no view looks different. Only the text in the message box is the right one, which one picture does not show.

Affects: all

Source: the app itself. The main window already takes over a draft this way when a chat comes back from behind another page (`set_covered`).

---

<details><summary>Problem</summary>

A draft is saved half a second after the last key, and closing a window drops a save that still waits. Pop out a chat, type a sentence and close the window at once: the sentence is gone. Pop out the chat that the main window shows, type, and press the button that returns it to the main window: the main window does not show the text, because it reads the draft again only after another chat was open. Typed text should stay, and both windows of a chat should show the same draft.

</details>

<details><summary>Review</summary>

Three reviews by fresh Claude Code subagents that did not write the change: one for correctness, one for rules and wording, one after the fixes.

- Closing a window without typing gave the draft a new time, which the sync with Teams takes for a change: fixed, only typed text is saved. With a test.
- A window that only got the focus could load the same draft again, move the caret and drop the undo steps: fixed, it asks for the time of the draft first.
- Text carried from a new chat into an existing one could be replaced by the older draft: fixed, only an unchanged editor takes a draft. With a test.
- The draft beside the chat in the thread pane was saved twice when a page covers the chat: fixed.
- Leaving a window in the middle of an input method composition saves half a second later, so the other window shows the older text until it gets the focus again: not fixed, saving the unfinished text would lose its formatting.
- If the database cannot be read, the editor can show an empty draft: not changed, it is older than this change and the stored draft stays.
- The button that returns the chat and the thread pane have no test of their own: not added, they call the same save as closing.
- Attached files, edits and replies under a channel post have no stored draft and are still lost with the window: not part of this change.

The last fix came after the third review and was not reviewed again.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- text_typed draft popped thread_pane composer::` (all passed). The new window test fails without the fix.

Not run: no real account. No Windows or macOS build; the diff has no platform code.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
