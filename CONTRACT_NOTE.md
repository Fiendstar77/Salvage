# Contract note

Guide for the Salvage work. The six sessions below are not done.

## Demo

`salvage-demo` is a small run of the success shape: 24 mixed nodes, one fixed
seed, kills, throttles, partitions, and a second run of that seed. `cargo run -p
salvage-demo -- 7` prints it. The demo is not sessions 2 through 6.

## Success

With a fixed seed, a simulated tower of 20 or more mixed nodes finishes every
job while nodes are randomly killed, throttled, and partitioned. The same seed
replays the exact same run.

## Sessions

1. Deterministic simulator, clock, and virtual network.
2. Membership and failure detection.
3. Agreement on cluster state.
4. Capability-aware scheduler.
5. Thermal and wear model driving throttle, quarantine, and re-placement.
6. Fault-injection tests and replay checks.
