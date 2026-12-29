<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

"Manage tags" in the menu of a team opens its tags with the people in them. Who may manage tags creates, renames and deletes them, and adds and removes people. Closes #1913.

| | Before | After |
|---|---|---|
| Menu of a team | No tags, only the web client had them | "Manage tags". Left out where the organization turned tags off |
| Page of the team | Only the members | A second tab "Tags": search, open a tag to see its people |
| May manage tags | - | Create a tag from a name and members, rename, delete, add and remove people |
| May not (by the organization, the team's setting, or as a guest) | - | Sees the tags and their people, without the entries to change them |

![Demo: the tags of a team with the people of one tag, and the dialog for a new tag](https://raw.githubusercontent.com/krzkawa/rusty-teams-mac-x64/8e09ac9b78542e9632a69077a9d14299fca28ccd/manage-tags.png)

- [ ] No visible change:

Affects: all

Removing the last person asks first, because Teams drops a tag with nobody in it. A change by somebody else meanwhile (`if-match`), a taken name and a reached limit each have their own text.

Sources: the wanted behaviour is from #1913, "Use tags to @mention groups in Microsoft Teams" (support.microsoft.com) and "Manage tags" (learn.microsoft.com). The requests, the rule who may manage tags (`canManageTags`) and the refusals are from the public script of Teams web `precompiled-web-worker-inner~4-93b3d712990e3d52`, modules 964552, 871429 and 267722. The endpoints are in `docs/research/internal-endpoints.md`, the five writes in `teams_requests.rs`.

---

<details><summary>Review</summary>

Two reviews by fresh Claude Code subagents that did not write the change: one for the requests and the state, one for the interface, the texts and the repository's rules.

- Enter in the dialog closed it and lost the name and the picks: fixed, with a test.
- A tag left open stayed on "Loading" when the page was opened again: fixed, with a test.
- An older answer could overwrite a change made meanwhile, for the list and for the people of a tag: fixed, a newer load replaces the running one, and it is read again after such a change.
- A failed reload replaced a good list with an error: fixed, with a test.
- People could not be picked with the keyboard: fixed, with a test.
- Two quick clicks could remove the last person without asking: fixed, the buttons wait for the answer.
- "Add people" offered people who are in the tag while they were still loading: fixed.
- The search for tags stayed when another team was opened: fixed.
- "Manage tags" also showed where the organization turned tags off: fixed. Until Teams told, it is shown.
- The endpoints were not listed: fixed.
- A refused create or rename loses what was typed: partly fixed. A taken name is now said in the dialog. Other refusals still come after it closed.
- The picker offers guests: not changed, nothing found says that Teams refuses them. If it does, a notice says that the change failed.

The fixes were not reviewed again.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- chatsvc:: pins::tags teams_requests people manage_team channel_menu team_tags tag_ layout_guard crate_layers create_team locale sidebar` (670 passed), and the page and the dialog by hand with `--demo`.

Not run: no real work account, so the requests are only compared with the script of Teams web. No Windows or macOS build; the diff has no platform code.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
