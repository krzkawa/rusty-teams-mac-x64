<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

A click on a notification or a due reminder from another organization now opens the message it is about, as it already does within one organization.

| You click | Before | After |
|---|---|---|
| A due reminder about an older message in another organization | The chat opens at its newest message | It opens at the message |
| A notification for a reply in a channel of another organization | Only the channel opens | The post with the reply opens |
| A notification for a chat that is hidden from the list | The organization switches, the chat does not open | The chat opens at the message |
| A notification of an organization that is not loaded yet | The chat opens | The chat opens, and the message once the organization is connected |
| A card of the app that came up before you switched the organization | Nothing, or the chat with the same id in the shown organization | Its own organization and message |
| An agent's draft or finished run, while another organization is shown | Its chat in your own organization opens | Its message there opens |
| An agent's draft while a guest organization is shown | The guest organization's settings for a chat with the same id decide if a notification shows | Your own organization's settings decide |
| A card of the app for another organization, with the window minimized | The window stays minimized | The window comes to the front |

- [x] No visible change: no view looks different. A click leads to another place, which a picture does not show.

Affects: all

Source: the app itself. Within one organization, `open_conversation` in `center.rs` opens the message already.

---

<details><summary>Problem</summary>

When you are in two organizations and set a reminder on a message in the second one, the reminder comes up while the first one is shown. Click it, and the app switches to the second organization and opens the chat, but at its newest message. You then have to look for the message the reminder is about. The same happens with notifications from the other organization. The request to switch carried only the id of the chat. A click should open the message, as it does within one organization.

</details>

<details><summary>Review</summary>

Three reviews by fresh Claude Code subagents that did not write the change: one for correctness, one for rules and wording, one after the merge of #1882.

- An organization that was not connected yet opened the chat and forgot the message: fixed, the message waits for the connection and is dropped when you open something else. With a test.
- A card that came up before a switch of organization looked in the wrong organization: fixed.
- `ROADMAP.md` said that a click opens the chat: fixed.
- A comment on the new target was inaccurate: fixed.
- `switch_org` had a parameter for the chat that no caller uses any more: removed.
- A message that waits for the connection could bring back an organization you had left, or close a new chat: fixed, with a test for each.
- From the CodeRabbit review of #1882, the settings of the guest organization decided about an agent's notification, "Mark as read" on it went to the guest organization, and the message was lost: fixed here.
- From the review bots here: a message that waits still opened after a detour to another chat and back: fixed, with a test that fails without it.
- The test counts the jump and does not check which message it goes to: not changed, the chat view takes the target before the test can read it.
- No test for the click in the notification center itself: not added, the test starts at the request that the click sends.

The fixes for the waiting message came after the third review and were not reviewed again.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- loaded_orgs remote_command notify activity_center proposal` (all passed), with main merged. The new test fails when the message is not passed on.

Not run: no real account with two organizations, and no click on a real notification. No Windows or macOS build; the diff has no platform code of its own.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
