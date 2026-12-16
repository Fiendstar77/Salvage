//! Small deterministic tower. One seed runs 24 mixed nodes through kills,
//! throttles, and partitions until every job is finished. The same seed
//! produces the same trace. This is not the membership, agreement, or
//! wear-model work.

use salvage_core::{NodeArchitecture, NodeState};

const NODES: u16 = 24;
const JOBS: u16 = 48;
const TICK_LIMIT: u32 = 2_000;

const BOOT: u8 = 1;
const KILL: u8 = 2;
const THROTTLE: u8 = 3;
const PARTITION: u8 = 4;
const ASSIGN: u8 = 5;
const FINISH: u8 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceEvent {
    pub tick: u32,
    pub node: u16,
    pub job: u16,
    pub kind: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub seed: u64,
    pub nodes: usize,
    pub jobs: usize,
    pub ticks: u32,
    pub finished: usize,
    pub unfinished: usize,
    pub trace: Vec<TraceEvent>,
}

#[derive(Clone, Copy)]
struct Node {
    arch: NodeArchitecture,
    state: NodeState,
    partitioned_for: u8,
    job: Option<u16>,
}

#[derive(Clone, Copy)]
struct Job {
    left: u16,
}

/// Run the demo tower from `seed`.
pub fn run(seed: u64) -> Report {
    let mut rng = seed;
    let mut nodes = boot_nodes();
    let mut jobs: Vec<Job> = (0..JOBS).map(|id| Job { left: 4 + (id % 9) }).collect();
    let mut trace = Vec::new();
    let mut finished = 0usize;
    let mut tick = 0u32;

    while finished < JOBS as usize && tick < TICK_LIMIT {
        for (id, node) in nodes.iter_mut().enumerate() {
            if node.partitioned_for > 0 {
                node.partitioned_for -= 1;
                continue;
            }
            if node.state == NodeState::ThermalThrottle {
                node.state = node
                    .state
                    .transition(NodeState::Ready)
                    .expect("throttle clears to ready");
            }
            if let Some(next) = boot_step(node.state) {
                node.state = node
                    .state
                    .transition(next)
                    .expect("boot step is registered");
                trace.push(TraceEvent {
                    tick,
                    node: id as u16,
                    job: u16::MAX,
                    kind: BOOT,
                });
            }
            if node.state != NodeState::Ready {
                continue;
            }
            let roll = draw(&mut rng, 100);
            if roll < 5 {
                if let Some(job) = node.job.take() {
                    trace.push(TraceEvent {
                        tick,
                        node: id as u16,
                        job,
                        kind: KILL,
                    });
                } else {
                    trace.push(TraceEvent {
                        tick,
                        node: id as u16,
                        job: u16::MAX,
                        kind: KILL,
                    });
                }
                node.state = node
                    .state
                    .transition(NodeState::Cold)
                    .expect("ready node can go cold");
            } else if roll < 12 {
                node.state = node
                    .state
                    .transition(NodeState::ThermalThrottle)
                    .expect("ready node can throttle");
                trace.push(TraceEvent {
                    tick,
                    node: id as u16,
                    job: node.job.unwrap_or(u16::MAX),
                    kind: THROTTLE,
                });
            } else if roll < 20 {
                node.partitioned_for = 1 + draw(&mut rng, 3) as u8;
                trace.push(TraceEvent {
                    tick,
                    node: id as u16,
                    job: node.job.unwrap_or(u16::MAX),
                    kind: PARTITION,
                });
            }
        }

        let mut index = 0;
        while index < nodes.len() {
            if nodes[index].partitioned_for > 0
                || nodes[index].job.is_some()
                || capacity(nodes[index]) == 0
            {
                index += 1;
                continue;
            }
            let Some(slot) = free_job(&jobs, &nodes) else {
                break;
            };
            nodes[index].job = Some(slot);
            trace.push(TraceEvent {
                tick,
                node: u16::try_from(index).expect("node id fits"),
                job: slot,
                kind: ASSIGN,
            });
            index += 1;
        }

        for (id, node) in nodes.iter_mut().enumerate() {
            if node.partitioned_for > 0 {
                continue;
            }
            let Some(slot) = node.job else {
                continue;
            };
            let step = capacity(*node);
            if step == 0 {
                continue;
            }
            let job = &mut jobs[slot as usize];
            job.left = job.left.saturating_sub(step);
            if job.left == 0 {
                node.job = None;
                finished += 1;
                trace.push(TraceEvent {
                    tick,
                    node: id as u16,
                    job: slot,
                    kind: FINISH,
                });
            }
        }

        tick += 1;
    }

    Report {
        seed,
        nodes: nodes.len(),
        jobs: jobs.len(),
        ticks: tick,
        finished,
        unfinished: jobs.iter().filter(|job| job.left > 0).count(),
        trace,
    }
}

fn boot_nodes() -> Vec<Node> {
    let archs = [
        NodeArchitecture::X86,
        NodeArchitecture::X86_64,
        NodeArchitecture::Armv7,
        NodeArchitecture::AArch64,
    ];
    (0..NODES)
        .map(|id| Node {
            arch: archs[(id % 4) as usize],
            state: NodeState::Cold
                .transition(NodeState::RailEnergized)
                .and_then(|state| state.transition(NodeState::Booting))
                .and_then(|state| state.transition(NodeState::Ready))
                .expect("cold boot path is registered"),
            partitioned_for: 0,
            job: None,
        })
        .collect()
}

fn boot_step(state: NodeState) -> Option<NodeState> {
    match state {
        NodeState::Cold => Some(NodeState::RailEnergized),
        NodeState::RailEnergized => Some(NodeState::Booting),
        NodeState::Booting => Some(NodeState::Ready),
        _ => None,
    }
}

fn free_job(jobs: &[Job], nodes: &[Node]) -> Option<u16> {
    jobs.iter().enumerate().find_map(|(slot, job)| {
        let slot = u16::try_from(slot).expect("job id fits");
        (job.left > 0 && nodes.iter().all(|node| node.job != Some(slot))).then_some(slot)
    })
}

fn capacity(node: Node) -> u16 {
    if node.partitioned_for > 0 {
        return 0;
    }
    let base = match node.arch {
        NodeArchitecture::X86 => 1,
        NodeArchitecture::Armv7 => 2,
        NodeArchitecture::X86_64 => 3,
        NodeArchitecture::AArch64 => 4,
    };
    match node.state {
        NodeState::Ready => base,
        NodeState::ThermalThrottle => base / 2,
        _ => 0,
    }
}

fn draw(state: &mut u64, span: u64) -> u64 {
    *state = state.wrapping_add(0xA5A5_5A5A_C3C3_3C3D);
    let mut mixed = *state;
    mixed ^= mixed >> 17;
    mixed = mixed.wrapping_mul(0x2127_59BB);
    mixed ^= mixed >> 13;
    mixed % span
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_seed_finishes_and_replays() {
        let first = run(7);
        let second = run(7);
        assert!(first.nodes >= 20);
        assert_eq!(first.finished, first.jobs);
        assert_eq!(first.unfinished, 0);
        assert_eq!(first.trace, second.trace);
        assert!(first.trace.iter().any(|event| event.kind == KILL));
        assert!(first.trace.iter().any(|event| event.kind == THROTTLE));
        assert!(first.trace.iter().any(|event| event.kind == PARTITION));
        assert_ne!(run(7).trace, run(8).trace);
    }
}
