<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

With a personal account, a PDF or any other file that is no picture is now refused with the reason. Before, it said "Upload failed." with a Retry that failed too. Part of #1939, the "until then" of its last paragraph. Sending and downloading such files with a personal account is still missing.

| Personal account | Before | After |
|---|---|---|
| Attach, drop or paste a PDF | A chip with "Upload failed." and Retry | "With a personal account, only PNG, JPG, GIF and WebP pictures up to 20 MB can be sent for now." |
| The same in New chat | "Files can be added once the chat exists.", which was not true | The same reason |
| The paperclip | A menu with "Couldn't load files." under the cloud files | The file dialog opens |
| Edit or Send on an agent's draft with a file | "Not connected" | The same reason |
| Pictures and voice messages | Work | The same |

![Demo of a personal account: an agent's draft with a file, and the reason why it cannot be sent](https://raw.githubusercontent.com/krzkawa/rusty-teams-mac-x64/b368fa90bf60a333506484d3760d3eed5845e759/personal-files.png)

- [ ] No visible change:

Affects: all

Work accounts change nowhere, except that an agent's draft with a file for a chat with people from outside now names that reason also while the app is not connected.

Source: #1939. Teams web does send these files. This only says honestly that the app cannot yet.

---

<details><summary>Review</summary>

Two reviews by fresh Claude Code subagents that did not write the change: one for correctness, one for the repository's rules and the texts.

- "Only pictures" was wrong for a HEIC or BMP photo or a picture over 20 MB, which cannot go either: fixed, the text names the formats and the size.
- An agent's draft with a file still said "not connected" on Send: fixed, the reason comes first.
- The test did not prove that the paperclip opens the file dialog, and not that a waiting file goes: fixed.
- Russian spelling and the Korean word for picture differed from the rest of the file: fixed.
- A comment could be read the wrong way round: fixed.
- The file dialog still offers every file, and the tooltip says "Attach file": not fixed, the reason comes right after the choice.

The fixes were not reviewed again.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- composer:: agent_direct attachment proposal locale i18n` (499 passed), before that also `chat_actions crate_layers` (passed), and the draft of an agent by hand with `--demo-personal`.

Not run: no real personal account. No Windows or macOS build; the diff has no platform code.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
