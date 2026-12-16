# Contract note

Guide for the Salvage work. This note is not a measured result. It does not
claim that a tower already finishes its jobs.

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
