//! A few back edges must not stretch the layering of a large flowchart.
//!
//! A layered graph (`depth` x `width`, two forward edges per node) plus
//! a handful of edges from late layers back to early ones has the same
//! natural depth as without them: the back edges are the feedback arc
//! set, and reversing them restores the layering. A cycle breaker that
//! reverses forward edges instead made 50 back edges turn 50 layers
//! into 350 and the layout from 0.1 s into seconds.

use flowmaid::model::Document;
use flowmaid::parser::parse_document;

/// Deterministic LCG, so the graph is the same on every run.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
}

/// `depth` x `width` nodes, two links from each to the next layer, and
/// `back_edges` links from the lower half to the upper.
fn layered(depth: usize, width: usize, back_edges: usize, seed: u64) -> String {
    let mut rng = Lcg(seed);
    let mut s = String::from("flowchart TD\n");
    for l in 0..depth - 1 {
        for w in 0..width {
            for _ in 0..2 {
                s += &format!("N{l}_{w} --> N{}_{}\n", l + 1, rng.next(width));
            }
        }
    }
    for _ in 0..back_edges {
        let from = depth / 2 + rng.next(depth / 2);
        let to = rng.next(depth / 2);
        let (a, b) = (rng.next(width), rng.next(width));
        s += &format!("N{from}_{a} --> N{to}_{b}\n");
    }
    s
}

fn layers(src: &str) -> usize {
    let Document::Flowchart(g) = parse_document(src).unwrap() else {
        panic!("not a flowchart")
    };
    let lo = flowmaid::layout::layout(&g);
    lo.nodes.iter().map(|p| p.layer).max().unwrap() + 1
}

/// Few and many back edges, wide and narrow graphs.
#[test]
fn back_edges_do_not_stretch_the_layering() {
    for (depth, width, back_edges, seed) in [
        (50, 20, 50, 1),
        (50, 20, 3, 2),
        (100, 5, 10, 2),
        (100, 5, 50, 1),
        (25, 10, 10, 1),
    ] {
        let n = layers(&layered(depth, width, back_edges, seed));
        assert!(
            n <= depth * 6 / 5,
            "{back_edges} back edges took {depth} x {width} to {n} layers"
        );
    }
}

// Graphs that are deep by nature stay as the walk lays them out. A cycle
// breaker that goes by degree cuts such a chain where the walk cuts the
// loops and folds it into a handful of rows (pipeline 260 -> 10 layers,
// approval flow 281 -> 4, phases of 10 steps 241 -> 10).

/// A 260-stage pipeline: every 5th stage retries 1-3 stages back, every
/// 40th rolls back to the start.
#[test]
fn a_chain_with_retry_loops_keeps_its_depth() {
    let mut s = String::from("flowchart TD\n");
    for i in 0..259 {
        s += &format!("S{i} --> S{}\n", i + 1);
    }
    for i in (5..260).step_by(5) {
        s += &format!("S{i} --> S{}\n", i - 1 - (i / 5) % 3);
    }
    for i in (40..260).step_by(40) {
        s += &format!("S{i} --> S0\n");
    }
    assert_eq!(layers(&s), 260);
}

/// An approval flow: step -> decision -> next step; "rejected" redoes the
/// step, and every 10th decision can send the whole phase back.
#[test]
fn an_approval_flow_with_loops_keeps_its_depth() {
    let mut s = String::from("flowchart TD\n");
    for i in 0..140 {
        s += &format!("W{i} --> D{i}\nD{i} --> W{}\nD{i} --> W{i}\n", i + 1);
        if i % 10 == 9 {
            s += &format!("D{i} --> W{}\n", i - 9);
        }
    }
    assert_eq!(layers(&s), 281);
}

/// Every step can go back to the start of its phase, so one link cut per
/// phase would break as many cycles as all of its loops; with and
/// without an input of its own to each phase.
#[test]
fn phases_that_restart_keep_their_depth() {
    for phase in [5, 10, 20] {
        for inputs in [false, true] {
            let mut s = String::from("flowchart TD\n");
            for i in 0..240 {
                s += &format!("W{i} --> W{}\n", i + 1);
                if i % phase != 0 {
                    s += &format!("W{i} --> W{}\n", i / phase * phase);
                } else if inputs {
                    s += &format!("In{i} --> W{i}\n");
                }
            }
            let n = layers(&s);
            assert!(n >= 241, "phases of {phase}: folded into {n} layers");
        }
    }
}
