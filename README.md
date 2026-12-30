[![Vladimir Trufanov, full-stack engineer in Florianópolis, Brazil. An illustration of the Hercílio Luz Bridge at dusk.](./floripa.svg)](https://qt.studio/)

I’ve spent nine years building web software, five of them in sports media. I work with TypeScript, React, Node.js and PHP. A question I keep coming back to is how to change one thing without losing the work around it.

**Available for remote work and contracts** from Brazil (UTC−3). [Portfolio](https://qt.studio/) / [Email](mailto:v@qt.studio)

### A small problem from my desk

In this example from [broken-streams](https://github.com/Qwantime/broken-streams), an AI client receives two calls to `city_time`. The connection drops exactly here.

```text
01   {"city":"Florianópolis"}
02   {"city":"東
```

<details>
<summary><strong>Which call can the client use?</strong></summary>

Only the first. The second city might be Tokyo (東京) or another place starting with the same character. Closing the string would turn a fragment into a real request. The client should report the interruption, even if it keeps the first call.

I put together [69 cases](https://github.com/Qwantime/broken-streams#cut) for testing AI clients. You can replay them locally with Node.js, one byte at a time, without a model or an API key.

</details>

### What happens when plans change?

- **A filmmaker rewrites one line.** [Change a caption in Creator Pulse](https://qt.studio/work/creator-pulse/) and the rest of the cut stays put. No new model call.
- **An editor rebuilds the front page during a migration.** My [WordPress to Payload importer](https://qt.studio/work/cms-migration/) preserved those edits as new stories arrived. Nine conflicts needed a human decision in the test run.
- **I close my terminal while an agent is working.** [qtbar-term](https://github.com/Qwantime/qtbar-term) restores the screen when I come back. I wrote it in Rust with just the standard library. [QtClean](https://github.com/Qwantime/qtclean) shows what those sessions left on disk.

### Fixes that shipped

I fixed how [FastMCP](https://github.com/punkpeye/fastmcp/pull/789) reports the address a client used and helped [mcp-remote](https://github.com/punkpeye/mcp-remote/pull/435) recover concurrent requests after a session expires.

Other merged fixes keep [old cursor replies out of a shell](https://github.com/dreamshiftdev/dreamshift/pull/7534), [emoji aligned in terminal images](https://github.com/tailor-platform/e2g/pull/30) and [storyboard images attached when a video moves](https://github.com/blotato/contentskills/pull/162).
