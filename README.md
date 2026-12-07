# Go

Go is a Rust CLI for writing down what a change should achieve and what would count as proof. It keeps the goal, definitions, evidence, and release checks in Git so they can be reviewed together.

The compiler flags terms that still need a definition and claims that still need evidence. It can also record work in small steps so a run can pick up again after an interruption. This is an experiment with a checked-in example. Live integrations are still research work.

## Try it

Run these commands from the repository root with stable Rust and Cargo installed.

```sh
cargo run -p blueprint-cli -- term validate
cargo run -p blueprint-cli -- goal compile
cargo test -p blueprint-cli --test cli
```

The example lives in [`.blueprint/`](.blueprint/). Start with [Getting started](docs/GETTING-STARTED.md) for more commands or the [overview](docs/OVERVIEW.md) for the design.
