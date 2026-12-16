use salvage_demo::run;

fn main() {
    let seed = std::env::args()
        .nth(1)
        .and_then(|text| text.parse::<u64>().ok())
        .unwrap_or(7);
    let first = run(seed);
    let second = run(seed);
    let matched = first.trace == second.trace;
    println!(
        "seed {seed}: {} nodes, {}/{} jobs finished in {} ticks, replay {}",
        first.nodes,
        first.finished,
        first.jobs,
        first.ticks,
        if matched { "matched" } else { "differed" }
    );
    if !matched || first.finished != first.jobs || first.unfinished != 0 {
        std::process::exit(1);
    }
}
