<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

The voice measurement for developers now says how good a call sounds, as a score from 1 to 5. Part of #816, part A: "Objective score for both (DNSMOS or ViSQOL), so 'better than Teams' is a number".

| `scripts/voice-measure.sh` | Before | After |
|---|---|---|
| Teams web and our client, both directions | How loud each band is | The same, and a score for the voice, the background and overall |
| Each stage of our microphone chain | How loud each band is | The same, and the scores |

- [x] No visible change: a script and an example for developers. The app does not use it.

Affects: none

The score is Microsoft's DNSMOS P.835. It needs no clean copy of what was said, which ViSQOL would. The script downloads the model from a fixed commit and checks it; it is not part of the app. Recordings stay on the computer. Without the model the script still prints the bands.

An example with two test recordings of DeepFilterNet, clean and with loud noise:

| score, 1 to 5 | clean | noisy |
|---|---|---|
| overall | 3.29 | 2.58 (-0.71) |
| voice | 3.55 | 3.60 (+0.05) |
| background | 4.17 | 2.69 (-1.49) |

The method of Microsoft's script in ONNX Runtime gives 3.29 / 3.55 / 4.18 and 2.58 / 3.60 / 2.68.

Source: #816, part A, and `dnsmos_local.py` in microsoft/DNS-Challenge. Nothing here is Teams behaviour.

---

<details><summary>Review</summary>

Two reviews by fresh Claude Code subagents that did not write the change: one for correctness, one for rules, licences and scope.

- Silence at the ends of a recording lowered the score: fixed, it is cut off first.
- A click or almost no sound still got a score: fixed, it needs a second of sound.
- Microsoft's script skips some windows from 17 s on because of a rounding error, ours does not: kept, and the module says so.
- A failed download stopped the whole measurement: fixed, only the scores are missing then.
- No test ran the model: added, ignored by default because it needs the download.
- `feat` would put a developer tool in the release notes: fixed, it is `test`.
- The source and licence of the model were not named: fixed.
- `mean` had a branch that never ran, and the usage text stood there twice: fixed.
- `voice_bands` accepts any name after `--part`: not changed, it did so before.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- --include-ignored voice_score voice_bands crate_layers` with the model (passed), and the `voice_score` example on the two recordings above.

Not run: the whole `voice-measure.sh`, because it needs a signed-in Teams web and two real test calls. So there is no score of Teams web against our client yet. No Windows or macOS build; the diff has no platform code.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
