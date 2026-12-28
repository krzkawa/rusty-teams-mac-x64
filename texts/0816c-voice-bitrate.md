<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

In a call on a good connection your voice is now sent with 64 kbit/s instead of 48. Part of #816: "Opus send bitrate 48-64 kbit/s when bandwidth allows".

| Connection | Before | After |
|---|---|---|
| Ten seconds with at most 1 % loss and 250 ms delay | 48 kbit/s | 64 kbit/s |
| More than 3 % loss, more than 400 ms, or too little room for your picture | 48 kbit/s | Back to 48 kbit/s at once, and no new try for 60 seconds |
| Teams names a bitrate or a playback limit of its own | Teams' value | Teams' value |

- [x] No visible change: it changes only what is sent. The call report lists every change as "voice bitrate".

Affects: all

Loss is what the other side reports for our voice. Without a fresh report the bitrate does not go up.

Source: #816, part B. The limits are our own choice, not Teams behaviour. ADR 0118 has the reasons.

---

<details><summary>Review</summary>

Two reviews by fresh Claude Code subagents that did not write the change: one for correctness in a call, one for rules and tests.

- A missing or old report counted as a clear connection: fixed.
- The state survived a change of the connection and gaps in the measurements: fixed, it starts over.
- A slow processor hid that the picture lacks bandwidth: fixed.
- The loss was not the one of the voice: fixed.
- 48000 stood in two places without a link: fixed, a test compares them.
- No decision record: added, ADR 0118.
- One test depended on timing and one could pass for the wrong reason: both rewritten.
- "No report yet" counted as a report from the second look on: found by the last test run, fixed.
- A failing change of the bitrate filled the log: fixed, it is logged once.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- voice_bitrate health::` (passed). Over a local WebRTC connection the encoder sent about 28 % more bytes per packet after going up, and the old size again after going back.

Not run: no call with a real account, so nobody has compared the sound by ear. No Windows or macOS build; the diff has no platform code.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
