<!-- claude-projects-attribution: {"github_login":"krzkawa"} -->
_Requested by **krzys** · [project thread](https://claude.ai/code/project/chan_013Y4BTyn1E6V9frYu1Bbn6k?thread=cmsg_013Y4BTyn1E6V9frYu1Bbn6kSUVapRKVQu6e1CfKCzebHF)_

### Summary

On Linux, a USB camera chosen as "(PipeWire)" now sends 1280x720 instead of a cropped 640x480. Fixes #1880.

A simulated camera, linked through a real PipeWire 1.0.5, listed the formats below. "Before" and "After" are what PipeWire agreed on with the app's camera code.

| Camera | Before | After |
|---|---|---|
| The formats from #1880, quality 720p | raw 640x480 at 30 fps | MJPEG 1280x720 at 30 fps |
| The same, quality 1080p | raw 640x480 at 30 fps | MJPEG 1920x1080 at 30 fps |
| MJPEG 720p, raw 640x480 and raw 720p | raw 640x480 | raw 1280x720 |
| Only 4:3 sizes | raw 640x480 | the same |
| Only 1920x1080 | raw 1920x1080 | the same |
| Any size, no frame rate given (as built-in cameras do) | raw 1280x720 | the same |

PipeWire takes the first entry of our list that the camera can do, whatever its size, and the first entry was "any raw size up to 720p". Now each usual 16:9 size has entries of its own, in the order `pick_format` uses for the direct entry of a camera: the wanted size, larger ones, smaller ones, raw before MJPEG, at least 30 fps. The old entries follow, so a camera without such a size works as before.

- [ ] No visible change:

Affects: Linux

Source: the report in #1880 with the camera's list of formats, and `pick_format` in `camera.rs`.

---

<details><summary>Review</summary>

Two reviews by fresh Claude Code subagents that did not write the change: one for correctness, one for rules and wording.

- PipeWire's libcamera nodes give no frame rates, so a slow raw 720p could win over MJPEG: fixed, MJPEG comes first there. Built-in cameras have no MJPEG and stay with raw.
- Raw 720p at 25 fps won over MJPEG 720p at 30 fps, unlike the direct entry: fixed.
- 1600x900 and 1024x576 were missing in the list of sizes: fixed.
- The test checks the order of sizes, not the choice between raw and MJPEG in the C code: not added, that needs a running PipeWire. I checked it with the simulated camera instead.

</details>

<details><summary>Tests</summary>

Ran: `cargo t -- camera pipewire` (all passed), and 15 simulated cameras by hand against PipeWire 1.0.5, six of them in the table.

Not run: no real camera, no Flatpak portal, no libcamera node. The simulated ones were linked by hand, without WirePlumber.

Tested: 0.12.0 on Linux (Ubuntu 24.04)

</details>

<details><summary>AI model</summary>

Claude Code, Opus 5.6 (high)

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01MgnzERr2RDmKv5TgohB4NA
