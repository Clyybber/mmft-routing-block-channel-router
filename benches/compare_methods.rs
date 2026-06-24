use mmft_board_router::{board_router::route_with_method, utils::read_input_from_file, board_router::channel_length, board_router::RouteMethod, board_router::BoardRouterOutput, board_router::BoardRouterOutputError};
use walkdir::WalkDir;
use std::collections::HashMap;

const DIR: &str = "./benches/cases/";
const ONLY_GROUPS: [&str; 0] = [];//["01_30x15_10_0.4_R_AvsB"];//"00_Unbiased01_30x15_10_0.4_R", "00_Unbiased02_30x15_10_0.4_O"];

fn compute_metrics() {
    let walker = WalkDir::new(DIR)
        .sort_by_file_name()
        .min_depth(1)
        .max_depth(1)
        .into_iter()
        .filter_map(|e| e.ok());
    for group in walker
    {
        if !group.path().is_dir() {
            continue;
        }

        let group_name = match group.path().components().last().unwrap() {
            std::path::Component::Normal(os_str) => os_str.to_str().unwrap().to_owned(),
            _ => panic!(),
        };

        if ONLY_GROUPS.len() > 0 && !ONLY_GROUPS.contains(&group_name.as_ref()) {
            continue
        }

        println!("{}: Started", group_name);
        let mut scores: HashMap<RouteMethod, Vec<f64>>= HashMap::new();
        if      group_name.ends_with("_AvsB") {
            scores.insert(RouteMethod::SortByBeeline, vec![]);
            scores.insert(RouteMethod::SortByShortestRoute, vec![]);
        }
        else if group_name.ends_with("_BvsC") {
            scores.insert(RouteMethod::SortByShortestRoute, vec![]);
            scores.insert(RouteMethod::ReSortByShortestRoute, vec![]);
        }
        else if group_name.ends_with("_AvsC") {
            scores.insert(RouteMethod::SortByBeeline, vec![]);
            scores.insert(RouteMethod::ReSortByShortestRoute, vec![]);
        }
        else if group_name.ends_with("_AvsBvsC") {
            scores.insert(RouteMethod::SortByBeeline, vec![]);
            scores.insert(RouteMethod::SortByShortestRoute, vec![]);
            scores.insert(RouteMethod::ReSortByShortestRoute, vec![]);
        }
        else {
            scores.insert(RouteMethod::SortByBeeline, vec![]);
            scores.insert(RouteMethod::SortByShortestRoute, vec![]);
            scores.insert(RouteMethod::ReSortByShortestRoute, vec![]);
        }

        for case in WalkDir::new(group.path())
            .min_depth(1)
            .max_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if case.path().is_file()
                && case
                    .path()
                    .extension()
                    .unwrap()
                    .eq_ignore_ascii_case("json")
            {
                let input = read_input_from_file(case.path()).expect("Error reading configuration");

                fn olen(output_board: &BoardRouterOutput) -> f64 {
                    match output_board {
                        Ok(o) => {
                            o.connections.iter().map(|(_, channels)|
                                channels.iter().map(|c| channel_length(c)).sum::<f64>()
                            ).sum::<f64>()
                        }
                        Err(BoardRouterOutputError::PartialResult(_)) => {
                            //println!("partial");
                            f64::INFINITY
                        }
                        Err(BoardRouterOutputError::NoConnectionsFound) | Err(BoardRouterOutputError::NoInputConnections) => {
                            f64::INFINITY
                        }
                    }
                }

                for (k, val) in scores.iter_mut() {
                    let output = route_with_method(&input, &k);
                    let score = olen(&output);
                    val.push(score);
                }
            }
        }

        let mut message = format!("{}: ", group_name);
        for (k, val) in &scores {
            let success_count = val.iter().filter(|s| s.is_finite()).count();
            // This average is not! comparable against other methods as it only considers successes in the respective method
            let avg = val.iter().filter(|s| s.is_finite()).sum::<f64>() / success_count as f64;
            message += &format!("[{:?}: {} ::: {}] ", k, success_count, avg);
        }
        println!("{}", message);

        let (scores_before, scores_after) =
            if      group_name.ends_with("_AvsB") {
                (scores[&RouteMethod::SortByBeeline].clone(),
                scores[&RouteMethod::SortByShortestRoute].clone())
            }
            else if group_name.ends_with("_BvsC") {
                (scores[&RouteMethod::SortByShortestRoute].clone(),
                scores[&RouteMethod::ReSortByShortestRoute].clone())
            }
            else if group_name.ends_with("_AvsC") {
                (scores[&RouteMethod::SortByBeeline].clone(),
                scores[&RouteMethod::ReSortByShortestRoute].clone())
            }
            else {
                let a = scores[&RouteMethod::SortByBeeline].clone();
                let b = scores[&RouteMethod::SortByShortestRoute].clone();
                let c = scores[&RouteMethod::ReSortByShortestRoute].clone();
                let count = a.into_iter().zip(b).zip(c).filter(|((a, b), c)| a.is_finite() && b.is_finite() && c.is_finite()).count();
                println!("Common success case count: {}", count);
                continue;
            };
        let deltas: Vec<_> = scores_before.into_iter().zip(scores_after).map(|(a, b)| b - a).filter(|s| s.is_finite()).collect();
        let count = deltas.len();
        let avg = deltas.iter().sum::<f64>() / deltas.len() as f64;
        println!("Avg improvement on {} common success cases: {}", count, avg);
    }
}

fn main() {
    println!("Comparing Routing Methods:");
    compute_metrics();
}
