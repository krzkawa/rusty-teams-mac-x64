<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

The camera background on macOS finds the person faster: Apple's Vision now gets the pixels of a frame directly. Until now every frame was encoded as a JPEG, which Vision had to decode again. Part of #1457.

| Time per mask, median (Intel Core i7-7700HQ) | Before | After |
|---|---|---|
| Balanced | 170 ms | 161 ms |
| Fast | 61 ms | 41 ms |

- [x] No visible change: the person is cut out as before, only sooner. On a test photo about 1.5% of the mask's points change sides.

Affects: macOS

**What it does not do:** both times are still above the 15 ms budget, so this Intel Mac keeps switching to the other model after the first seconds. I had no Apple Silicon Mac, so the time there is still open in #1457, as are flicker, energy and a real call.

---

<details><summary>Review</summary>

Two reviews by fresh Claude Code subagents that did not write the change: one for memory safety and the CoreVideo calls, one for behaviour and the repository's rules. No bug found.

- The test used one plain colour and only even sizes: fixed, it has four colours and odd sizes now.
- The comment in `Cargo.toml` named only the mask as a CoreVideo buffer: fixed.
- The gain does not bring the Intel Mac below the budget: said above.
- If writing the pixels panics, the buffer is released while locked: not fixed, no frame was found that does this.
- CoreVideo does not promise that a new buffer is zeroed, and Rust asks for that in a byte slice: not fixed, only libyuv writes there and nothing reads it before.

A one-line compile fix for macOS and the new test came after the reviews.

</details>

<details><summary>Tests</summary>

On the Mac (Intel, macOS 15.7.7):

- All 12 `vision` tests of `calling` passed. Clippy has no warning in `vision.rs`.
- Old and new code ran on the same photo, 120 frames that move, stand still and jump, three runs each. The medians of the runs are within 0.4 ms of each other for the new code.
- One run with debug assertions, where objc2 checks the types of every call: no panic.
- `leaks`: 0 leaks. Peak memory is the same as before (233 MB and 234 MB).
- Keeping one Vision request for all frames was measured too: it is not faster, and its fast masks change even on a still picture, so every frame keeps a request of its own.

On Linux: `cargo t vision` (all passed).

Not run: Apple Silicon, a real call, the whole app on macOS.

Tested: 0.12.0 on macOS 15.7.7 and Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
