use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};
use core::fmt::Debug;
use std::hash::Hash;

use indexmap::IndexMap;

const INITIAL_PATH_CAPACITY: usize = 8;
const DEFAULT_HEURISTIC_BIAS: f64 = 1.0;

#[derive(PartialEq, Debug)]
pub struct SpecialCost {
    desired: f64,
    estimate: f64,
    pub cost: f64,
    total: f64,
}

impl Eq for SpecialCost {}

impl PartialOrd for SpecialCost {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        (other.desired-other.total).abs().partial_cmp(&(self.desired-self.total).abs())
    }
}

impl Ord for SpecialCost {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}

#[derive(Eq, Debug)]
pub struct DStarNode<N: Eq + Copy + Debug> {
    pub node: N,
    pub cost: SpecialCost,
    pub previous: Option<N>,
    prev_id: Option<usize>,
}

impl<N: Eq + Copy + Debug + Hash> Hash for DStarNode<N> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.node.hash(state);
        self.previous.hash(state);
    }
}

impl<'a, N: Eq + Copy + Debug> PartialEq for DStarNode<N> {
    fn eq(&self, other: &Self) -> bool {
        self.node == other.node && self.previous == other.previous
    }
}

impl<'a, N: Eq + Copy + Debug> PartialOrd for DStarNode<N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<'a, N: Eq + Copy + Debug> Ord for DStarNode<N> {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.cost > other.cost {
            Ordering::Greater
        } else if self.cost < other.cost {
            Ordering::Less
        } else {
            Ordering::Equal
        }
    }
}

// The heuristic may only depend on the current node, not the path
// but the cost may depend on the whole path
pub fn desired_star<N: Eq + Copy + Debug + Hash>(
    start: Vec<N>,
    heuristic: &dyn Fn(&N) -> f64,
    successors: &dyn Fn(&DStarNode<N>) -> Vec<(N, f64)>,
    is_target: &dyn Fn(&N) -> bool,
    heuristic_bias: Option<f64>,
    desired: Option<f64>
) -> Option<VecDeque<N>> {
    let mut open = BinaryHeap::<DStarNode<N>>::new();
    let bias = heuristic_bias.unwrap_or(DEFAULT_HEURISTIC_BIAS);
    let mut closed = IndexMap::new();
    let desiredLength = desired.unwrap_or(0.);
    start.into_iter().for_each(|n| {
        let h = heuristic(&n);
        open.push(DStarNode::<N> {
            node: n,
            cost: SpecialCost {
                desired: desiredLength,
                estimate: h,
                cost: 0.,
                total: h,
            },
            previous: None,
            prev_id: None,
        })
    });

    let mut target = None;

    while !open.is_empty() {
        let candidate = open.pop().unwrap();

        if is_target(&candidate.node) {
            target = Some(candidate);
            break;
        } else if closed.contains_key(&candidate.node) {
            continue;
        }

        let ns = successors(&candidate);
        let i = closed.len();
        ns.into_iter().for_each(|(n, c)| {
            let h = heuristic(&n);
            let nc = c + candidate.cost.cost;
            open.push(DStarNode::<N> {
                node: n,
                cost: SpecialCost {
                    desired: desiredLength,
                    estimate: h,
                    cost: nc,
                    total: nc + h
                },
                previous: Some(candidate.node),
                prev_id: Some(i),
            })
        });
        closed.insert(candidate.node, candidate);
    }

    match target {
        Some(t) => {
            let mut path = VecDeque::with_capacity(INITIAL_PATH_CAPACITY);
            path.push_front(t.node);
            let mut node = &t;
            while node.previous.is_some() {
                node = &closed.get(&node.previous.unwrap()).unwrap();
                path.push_front(node.node);
            }
            Some(path)
        }
        None => None,
    }
}

