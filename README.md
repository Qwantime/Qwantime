<p><a href="https://qt.studio/"><img src="./screen.svg" alt="Vladimir Trufanov, full-stack engineer. My portfolio at qt.studio."></a><br><a href="https://qt.studio/web/"><img src="./art/web.svg" alt="Web apps" width="25%"></a><a href="https://qt.studio/ai/"><img src="./art/ai.svg" alt="AI tools" width="25%"></a><a href="https://qt.studio/mac/"><img src="./art/mac.svg" alt="Mac apps" width="25%"></a><a href="https://qt.studio/speed/"><img src="./art/speed.svg" alt="Site speed" width="25%"></a></p>

I’ve spent nine years building websites, five in sports media. I work on the pages readers see and the tools editors use to get a story out.

**Open to remote roles and contracts** from Florianópolis, Brazil (UTC−3). [Email me](mailto:v@qt.studio) or [download my CV (PDF)](https://qt.studio/cv/Vladimir-Trufanov-EN.pdf).

### Selected work

**[Moving a newsroom from WordPress to Payload](https://qt.studio/work/cms-migration/)**<br>My test import flagged 232,878 conflicts. Almost all came from one checkbox. Once I treated “empty” and “off” as the same value, the editor had nine stories to review.

**[Edit a caption in Creator Pulse](https://qt.studio/work/creator-pulse/#caption-demo)**<br>A filmmaker wanted an AI rough cut she could still edit. I built it so she could change a single line and keep the timing. Try it on the pottery reel.

**[Faster hotel searches on Bron-top](https://qt.studio/speed/#measured)**<br>I run a rental site with 5,000 listings. I got the query for 20 hotels down from 2,607 ms to 123 ms and checked that it returned the same prices in the same order.

### The little computer above

I drew it in Rust, one ray per character. Run `cargo run --locked` in [the profile repo](https://github.com/Qwantime/Qwantime) and [my terminal emulator](https://github.com/Qwantime/qtbar-term) will redraw it from a snapshot.

I built that emulator so I could close the window while a coding agent kept working. [Replay the test](https://qt.studio/mac/#terminal-replay).

<details>
<summary>More code and five merged fixes</summary>

[broken-streams](https://github.com/Qwantime/broken-streams#cut) has 69 test cases for AI clients. What should a client do if the connection drops halfway through the second tool call?

- [FastMCP](https://github.com/punkpeye/fastmcp/pull/789) now gives custom routes the URL the client used.
- [mcp-remote](https://github.com/punkpeye/mcp-remote/pull/435) recovers concurrent requests after a session expires.
- [Dreamshift](https://github.com/dreamshiftdev/dreamshift/pull/7534) keeps stale cursor replies out of the shell when a terminal reopens.
- [e2g](https://github.com/tailor-platform/e2g/pull/30) keeps columns aligned when terminal output includes emoji.
- [ContentSkills](https://github.com/blotato/contentskills/pull/162) keeps storyboard images with a video when you rename or copy it.

</details>
