# Architecture

The Cargo workspace separates public API, shared core types, native window
configuration, event types, and the runtime event loop. The public `rustywin`
crate re-exports these types so application developers do not need to depend on
each implementation crate directly.

Current dependency direction:

```text
rustywin -> rustywin-runtime -> rustywin-window + rustywin-events + rustywin-core
rustywin-events -> rustywin-core
```

The other workspace crates have crate-level documentation and compile, but do
not expose subsystem implementations yet. Add behavior before growing their
cross-crate dependencies. There is no renderer or widget tree currently.
