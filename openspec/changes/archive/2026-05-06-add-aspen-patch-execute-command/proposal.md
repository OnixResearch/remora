# Add Aspen Patch execute command

## Why

The Aspen adapter can validate mapping evidence and record a dry-run request, but operators still need a bounded, explicit execute seam that can call a local Aspen publisher without linking Changebot to an in-flight Aspen crate API.

## What Changes

- Add an opt-in `aspen-patch-execute` CLI command that accepts the existing Aspen Patch input JSON and an explicit publisher command.
- Send the validated `AspenPatchCreateRequest` as JSON on stdin to the publisher command.
- Require bounded JSON stdout matching `AspenPatchCreateResponse`, reject non-zero exits, timeouts, malformed responses, and oversized output before recording success.
- Write request/result artifacts alongside a command receipt for operator evidence.
