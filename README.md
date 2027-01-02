<p><a href="https://qt.studio/"><img src="./screen.svg" alt="Vladimir Trufanov, full-stack engineer. My portfolio at qt.studio."></a><br><a href="https://qt.studio/web/"><img src="./art/web.svg" alt="Web apps" width="25%"></a><a href="https://qt.studio/ai/"><img src="./art/ai.svg" alt="AI tools" width="25%"></a><a href="https://qt.studio/mac/"><img src="./art/mac.svg" alt="Mac apps" width="25%"></a><a href="https://qt.studio/speed/"><img src="./art/speed.svg" alt="Site speed" width="25%"></a></p>

I’ve spent nine years building for the web, almost six of them in sports media. I move live sites to new stacks and build tools for editors and for coding agents.

**Open to remote roles and contracts** from Florianópolis, Brazil (UTC−3). [Email me](mailto:v@qt.studio) or [download my CV (PDF)](https://qt.studio/cv/Vladimir-Trufanov-EN.pdf).

### Open source

My fixes ship in two npm packages. Together the packages had 15 million downloads in December 2026.

**[mcp-remote](https://github.com/punkpeye/mcp-remote/pull/435)**, 12.1 million. It connects local AI apps to remote MCP servers.<br>When a server dropped the session, one request recovered and the ones around it failed. Now they all wait for the new session and are sent again.

**[FastMCP for TypeScript](https://github.com/punkpeye/fastmcp/pull/789)**, 3 million. It’s a framework for building MCP servers.<br>Custom routes now see the host and port the client used. Before, a redirect could send people to a port where nothing was listening.

**[ContentSkills by Blotato](https://github.com/blotato/contentskills/pull/162)**, a toolkit for AI videos.<br>A video keeps its uploaded pictures when you rename or copy it. Before, they could disappear without a warning.

[Dreamshift](https://github.com/dreamshiftdev/dreamshift/pull/7534) and [Tailor’s e2g](https://github.com/tailor-platform/e2g/pull/30) merged my terminal fixes. I also publish [broken-streams](https://github.com/Qwantime/broken-streams#cut), 69 test cases for AI clients. What should yours do when the connection drops halfway through the second tool call?

### Selected work

**[Moving a newsroom from WordPress to Payload](https://qt.studio/work/cms-migration/)**<br>My test import flagged 232,878 conflicts. Almost all came from one checkbox. Once I treated “empty” and “off” as the same value, the editor had nine stories to review.

**[Edit a caption in Creator Pulse](https://qt.studio/work/creator-pulse/#caption-demo)**<br>A filmmaker wanted an AI rough cut she could still edit. I built it so she could change a single line and keep the timing. Try it on the pottery reel.

**[Faster hotel searches on Bron-top](https://qt.studio/speed/#measured)**<br>I run a rental site with 5,000 listings. I got the query for 20 hotels down from 2,607 ms to 123 ms and checked that it returned the same prices in the same order.

### Draw the Q in your terminal

Run `cargo run --locked` in [this repo](https://github.com/Qwantime/Qwantime), in a window of at least 106 × 46 characters. The drawing passes through [qtbar-term](https://github.com/Qwantime/qtbar-term), the Rust terminal emulator I wrote for my Mac. [Watch it restore a session](https://qt.studio/mac/#terminal-replay).
