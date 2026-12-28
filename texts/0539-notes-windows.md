<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

"Pop out chat" on your notes now opens the notes of the organization you are in, also when the notes of another organization already have a window.

| Situation | Before | After |
|---|---|---|
| The notes of your own organization have a window, and you pop out the notes of a guest organization | The first window comes to the front, with the notes of your own organization | The notes of the guest organization open in a window of their own |
| Title of a chat window of a guest organization | "Dana Demo (You)" | "Dana Demo (You) \| Fabrikam" |

![The notes of Fabrikam in front, the notes of the own organization on the right](https://raw.githubusercontent.com/krzkawa/rusty-teams-mac-x64/a52924bc76c342d3e15054be396b8971cb8b068c/notes-windows.png)

The picture shows the demo with one note added to the guest organization, only for the picture. It has no title bars, because the test display draws none.

- [ ] No visible change:

Affects: all

Source: the app itself. `loaded_orgs.rs` says "every org has its own notes chat under the same id", and the chat windows were remembered by that id alone. The organization in the title is our own addition, because two notes windows look alike.

---

<details><summary>Problem</summary>

When you are in two organizations, pop out your notes in the first one, switch to the second one and pop out your notes there. No window with the notes of the second organization opens. The window of the first one comes to the front instead, and what you write there stays in the first organization. Each organization should get its own window. Found while looking at #539, which is about chat windows and accounts.

</details>

<details><summary>Review</summary>

Two reviews by fresh Claude Code subagents that did not write the change: one for correctness, one for rules and wording.

- Two notes windows look alike, so a note could still go to the wrong organization: fixed, the title names the guest organization.
- The test counted windows only: fixed, it now checks that the right one comes to the front.
- The commit message could be read as if the app sent notes to the wrong place: fixed.
- A comment was a fragment: fixed.
- When a guest organization removes you, its chat windows stay open, and after opening the organization again a chat can have two windows: not changed. The windows stayed before too, and closing them needs a decision about unsent text.
- An agent's draft is also looked up by the id of the chat alone (`agent_api/mod.rs`): not changed here, because it is a different part. I have not checked if it can really be sent in the wrong organization.
- No test for a chat that changes its id while it has a window: not added, the change there is only the organization in the key.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- loaded_orgs chat_pop_out pop_out unsent rekey popped` (all passed). The new test fails without the fix. Also tried by hand with `--demo` and two organizations.

Not run: no real account with two organizations. No Windows or macOS build; the diff has no platform code.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
