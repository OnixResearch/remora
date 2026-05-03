# Safety Contract: changebot

- Core logic is deterministic and does not perform IO.
- Public APIs return typed errors instead of panicking.
- Unsafe code is forbidden unless this document is updated with proof obligations.
