# Design

`changebot-std` owns provider execution evidence, so `ReviewCommentResult` is the right seam for the publication channel. Adapters determine channel from their validated request selection, not by guessing from provider response URLs.

The CLI report adds a bounded `comment_details` list parallel to existing `comment_urls`. Each detail includes stable result id, URL, and channel string. Existing counts and URL arrays stay unchanged.

The core remains unchanged: it emits neutral review comment effects and optional anchors, but does not know whether a provider posted inline or fell back.
