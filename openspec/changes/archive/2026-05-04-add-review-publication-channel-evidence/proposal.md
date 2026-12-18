# Add review publication channel evidence

## Why

Changebot can publish review comments either as true inline comments or as issue-thread/summary fallback comments. Operators need bounded, neutral report evidence showing which channel was used for each posted comment without inspecting provider URLs or logs.

## What Changes

- Extend shell review comment publication results with a neutral publication channel.
- Include bounded per-comment details in review publication reports.
- Keep channel values provider-neutral and explicit: inline review comment versus issue-thread fallback.
- Preserve existing URL/count report fields for compatibility.
