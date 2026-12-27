# Strict Rust + Topcoat

A Rust template for building server-rendered sites without a database with [Topcoat](https://github.com/tokio-rs/topcoat). Start with two working pages, strict Clippy checks, and a test suite.

## Get started

Choose **Use this template** on GitHub, clone your new repository, then run these commands from its root with [mise](https://mise.jdx.dev/) installed:

```sh
mise trust
mise bootstrap --only tools
mise run dev
```

Open the local URL printed by the server. Run `mise run check` to verify the project.
