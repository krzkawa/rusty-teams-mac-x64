<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

A draft that an AI agent writes for your notes no longer shows up in the notes of a guest organization, where "Send" would have put it into the wrong organization.

| While a guest organization is shown | Before | After |
|---|---|---|
| An agent has a draft for the notes of your own organization | Its card also shows in the guest organization's notes, and "Send" sends it there | The card shows only in your own organization |
| Click on a draft or a finished agent run in Activity, the agents panel or a notification | Opens the chat with the same id in the guest organization, or nothing | Switches to your own organization and opens the chat there |
| Notes of the guest organization are open when a draft arrives | The draft counts as seen | It stays unseen |
| "Let an agent write here" and "Delegate" | Offered, but they act on your own organization | Not offered |

![Chat menu in your own organization on the left, in the guest organization on the right](https://raw.githubusercontent.com/krzkawa/rusty-teams-mac-x64/4b99fef0aec99f6bf5b8a547faf4db90b3985c76/agent-draft-org.png)

- [ ] No visible change:

Affects: all

Source: ADR 0041, "MCP agents, agent runs and the macOS menu stay with the home org". This is a function of our own, Teams has none like it.

---

<details><summary>Problem</summary>

When an agent proposes a text for your notes and you then switch to a guest organization and open the notes there, the card with the draft shows there too. If you press "Send", the text goes into the notes of the guest organization. Every organization has a notes chat with the id `48:notes`, and drafts were looked up by that id alone. A draft should show and be sent only in the organization the agent works in. Found by a review of #1881.

</details>

<details><summary>Review</summary>

Three reviews by fresh Claude Code subagents that did not write the change: one for correctness, one for rules and wording, one for the changes made after the first two.

- The notes of a guest organization marked the draft as seen: fixed, with a test.
- Your own organization, hidden behind the guest organization, marked new drafts as seen: fixed.
- Notifications, Activity and the agents panel opened the chat in the shown organization: fixed.
- The mark for a draft stood on the wrong row of the chat list: fixed.
- "Delegate" in a guest organization gave agents access to the notes of your own organization: fixed, it is not offered there.
- `docs/agent-actions.md` did not mention guest organizations: fixed.
- After the switch the chat opens, but does not jump to the message of a proposed reaction or edit: not fixed, a switch of organization carries only the chat today.
- A chat that is not in the chat list does not open after the switch: not fixed, the same is true for every switch from a notification.
- No test for the click on a notification and for the hidden menu entries: not added; the shared function that switches the organization has one.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- proposal activity_center delegate chat_menu loaded_orgs layout_guard` (all passed; `layout_guard` ran before the last two small commits, which change no layout). The two new tests fail without the fix. Chat menus compared by hand with `--demo` in both organizations.

Not run: no real account with two organizations. No Windows or macOS build; the diff has no platform code of its own.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
