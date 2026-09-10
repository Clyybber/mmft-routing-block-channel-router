#![allow(dead_code)]
#![allow(unused_variables)]
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
};

use mmft_board_router::board_router::{
    compute_ports, route, ComputePortsInput, ComputePortsOutput, ConnectionID, Layout, RouteInput, RouteInputConnection,
    route_with_method, RouteMethod
};
use threadpool::ThreadPool;

use nanoid::nanoid;
use rand::Rng;

const DIR: &str = "./benches/cases";
const MAX_PORTS: usize = 100000000;

fn main() {
    // Be careful, this may run for several days ...
    //generate_benchmarks();

    //set1(250, false);
    //set2(250, false);
    //set3(100, false);
    //set4(100, false);
    //set5(100, false);
    //set6(100, false);
    //set7(250, false);
    //set8(250, false);
    //set9(250, false);
    //set10(250, false);
    //set11(250, false);
    //set12(250, false);
    //set13(250, false);
    //set14(250, false);
    //set15(250, false);
    //set16(250, false);
    //set17(250, false);
    //set18(250, false);
    //set19(250, false);
    //set20(250, false);

    setContrastive(10, true);
}

fn generate_benchmarks() {
    let n_cases_per_group = 250;
    let n_workers = 4;

    let pool = ThreadPool::new(n_workers);
    pool.execute(move || {
        set1(n_cases_per_group, true);
    });
    pool.execute(move || {
        set2(n_cases_per_group, true);
    });
    pool.execute(move || {
        set3(n_cases_per_group, true);
    });
    pool.execute(move || {
        set4(n_cases_per_group, true);
    });
    pool.execute(move || {
        set5(n_cases_per_group, true);
    });
    pool.execute(move || {
        set6(n_cases_per_group, true);
    });
    pool.execute(move || {
        set7(n_cases_per_group, true);
    });
    pool.execute(move || {
        set8(n_cases_per_group, true);
    });
    pool.execute(move || {
        set9(n_cases_per_group, true);
    });
    pool.execute(move || {
        set10(n_cases_per_group, true);
    });
    pool.execute(move || {
        set11(n_cases_per_group, true);
    });
    pool.execute(move || {
        set12(n_cases_per_group, true);
    });
    pool.execute(move || {
        set13(n_cases_per_group, true);
    });
    pool.execute(move || {
        set14(n_cases_per_group, true);
    });
    pool.execute(move || {
        set15(n_cases_per_group, true);
    });
    pool.execute(move || {
        set16(n_cases_per_group, true);
    });
    pool.execute(move || {
        set17(n_cases_per_group, true);
    });
    pool.execute(move || {
        set18(n_cases_per_group, true);
    });
    pool.execute(move || {
        set19(n_cases_per_group, true);
    });
    pool.execute(move || {
        set20(n_cases_per_group, true);
    });

    pool.join();
}

fn set1(cases: usize, silent: bool) {
    generate_case_group(
        "01_30x15_10_0.4_R",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 10,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 30.0,
            board_height: 15.0,
            channel_width: 0.4,
            channel_spacing: 0.4,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Rectilinear,
        },
    )
}

fn set2(cases: usize, silent: bool) {
    generate_case_group(
        "02_30x15_10_0.4_O",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 10,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 30.0,
            board_height: 15.0,
            channel_width: 0.4,
            channel_spacing: 0.4,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Octilinear,
        },
    )
}

fn set3(cases: usize, silent: bool) {
    generate_case_group(
        "03_30x15_20_0.2_R",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 20,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 30.0,
            board_height: 15.0,
            channel_width: 0.2,
            channel_spacing: 0.2,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Rectilinear,
        },
    )
}

fn set4(cases: usize, silent: bool) {
    generate_case_group(
        "04_30x15_20_0.2_O",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 20,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 30.0,
            board_height: 15.0,
            channel_width: 0.2,
            channel_spacing: 0.2,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Octilinear,
        },
    )
}

fn set5(cases: usize, silent: bool) {
    generate_case_group(
        "05_30x15_30_0.1_R",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 30,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 30.0,
            board_height: 15.0,
            channel_width: 0.1,
            channel_spacing: 0.1,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Rectilinear,
        },
    )
}

fn set6(cases: usize, silent: bool) {
    generate_case_group(
        "06_30x15_30_0.1_O",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 30,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 30.0,
            board_height: 15.0,
            channel_width: 0.1,
            channel_spacing: 0.1,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Octilinear,
        },
    )
}

fn set7(cases: usize, silent: bool) {
    generate_case_group(
        "07_105x15_20_0.4_R",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 20,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 105.0,
            board_height: 15.0,
            channel_width: 0.4,
            channel_spacing: 0.4,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Rectilinear,
        },
    )
}

fn set8(cases: usize, silent: bool) {
    generate_case_group(
        "08_105x15_20_0.4_O",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 20,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 105.0,
            board_height: 15.0,
            channel_width: 0.4,
            channel_spacing: 0.4,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Octilinear,
        },
    )
}

fn set9(cases: usize, silent: bool) {
    generate_case_group(
        "09_105x15_30_0.2_R",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 30,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 105.0,
            board_height: 15.0,
            channel_width: 0.2,
            channel_spacing: 0.2,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Rectilinear,
        },
    )
}

fn set10(cases: usize, silent: bool) {
    generate_case_group(
        "10_105x15_30_0.2_O",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 30,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 105.0,
            board_height: 15.0,
            channel_width: 0.2,
            channel_spacing: 0.2,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Octilinear,
        },
    )
}

fn set11(cases: usize, silent: bool) {
    generate_case_group(
        "11_105x15_40_0.1_R",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 40,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 105.0,
            board_height: 15.0,
            channel_width: 0.1,
            channel_spacing: 0.1,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Rectilinear,
        },
    )
}

fn set12(cases: usize, silent: bool) {
    generate_case_group(
        "12_105x15_40_0.1_O",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 40,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 105.0,
            board_height: 15.0,
            channel_width: 0.1,
            channel_spacing: 0.1,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Octilinear,
        },
    )
}

fn set13(cases: usize, silent: bool) {
    generate_case_group(
        "13_105x15_50_0.1_R",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 50,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 105.0,
            board_height: 15.0,
            channel_width: 0.1,
            channel_spacing: 0.1,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Rectilinear,
        },
    )
}

fn set14(cases: usize, silent: bool) {
    generate_case_group(
        "14_105x15_50_0.1_O",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 50,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 105.0,
            board_height: 15.0,
            channel_width: 0.1,
            channel_spacing: 0.1,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Octilinear,
        },
    )
}

fn set15(cases: usize, silent: bool) {
    generate_case_group(
        "15_105x105_50_0.4_R",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 50,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 105.0,
            board_height: 105.0,
            channel_width: 0.4,
            channel_spacing: 0.4,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Rectilinear,
        },
    )
}

fn set16(cases: usize, silent: bool) {
    generate_case_group(
        "16_105x105_50_0.4_O",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 50,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 105.0,
            board_height: 105.0,
            channel_width: 0.4,
            channel_spacing: 0.4,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Octilinear,
        },
    )
}

fn set17(cases: usize, silent: bool) {
    generate_case_group(
        "17_105x105_100_0.2_R",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 100,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.3,
            max_relative_distance_y: 0.3,
            use_incremental: true,
            silent,

            board_width: 105.0,
            board_height: 105.0,
            channel_width: 0.2,
            channel_spacing: 0.2,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Rectilinear,
        },
    )
}
fn set18(cases: usize, silent: bool) {
    generate_case_group(
        "18_105x105_100_0.2_O",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 100,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.3,
            max_relative_distance_y: 0.3,
            use_incremental: true,
            silent,

            board_width: 105.0,
            board_height: 105.0,
            channel_width: 0.2,
            channel_spacing: 0.2,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Octilinear,
        },
    )
}

fn set19(cases: usize, silent: bool) {
    generate_case_group(
        "19_105x105_200_0.2_R",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 200,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.2,
            max_relative_distance_y: 0.2,
            use_incremental: true,
            silent,

            board_width: 105.0,
            board_height: 105.0,
            channel_width: 0.2,
            channel_spacing: 0.2,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Rectilinear,
        },
    )
}

fn set20(cases: usize, silent: bool) {
    generate_case_group(
        "20_105x105_200_0.2_O",
        &RandomGenerationOptions {
            n_cases: cases,
            n_connections: 200,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.2,
            max_relative_distance_y: 0.2,
            use_incremental: true,
            silent,

            board_width: 105.0,
            board_height: 105.0,
            channel_width: 0.2,
            channel_spacing: 0.2,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Octilinear,
        },
    )
}

fn generate_case_group_with_methods(group_name: &str, options: &RandomGenerationOptions, methods: &[RouteMethod]) {
    println!("{}",group_name);
    let cases_path = Path::new(DIR);
    let case_batch = random_cases(options, methods, false); // One succesful method suffices
    let case_batch_path = cases_path.join(group_name);
    let _ = fs::create_dir_all(&case_batch_path);
    write_to_files(&case_batch_path, &case_batch);
}

fn generate_case_group(group_name: &str, options: &RandomGenerationOptions) {
    generate_case_group_with_methods(&(group_name.to_owned() + "_AvsB"), options, &[RouteMethod::SortByBeeline, RouteMethod::SortByShortestRoute]);
    generate_case_group_with_methods(&(group_name.to_owned() + "_BvsC"), options, &[RouteMethod::SortByShortestRoute, RouteMethod::ReSortByShortestRoute]);
    generate_case_group_with_methods(&(group_name.to_owned() + "_AvsC"), options, &[RouteMethod::SortByBeeline, RouteMethod::ReSortByShortestRoute]);
    generate_case_group_with_methods(&(group_name.to_owned() + "_AvsBvsC"), options, &[RouteMethod::SortByBeeline, RouteMethod::SortByShortestRoute, RouteMethod::ReSortByShortestRoute]);
}

// Return all cases where a single connection is perturbed by 1 unit in x or y direction from the input
fn perturbedConnections(input: &RouteInput) -> Vec<RouteInput> {
    let mut perturbed_cases = Vec::new();

    let ComputePortsOutput { ports_x, ports_y } = compute_ports(ComputePortsInput {
        board_width: input.board_width,
        board_height: input.board_height,
        pitch: input.pitch,
        pitch_offset_x: input.pitch_offset_x,
        pitch_offset_y: input.pitch_offset_y,
    });

    for (conn_idx, connection) in input.connections.iter().enumerate() {
        for (port_idx, port) in connection.ports.iter().enumerate() {
            let directions = [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)];
            for (dx, dy) in directions.iter() {
                let mut new_input = input.clone();
                let mut new_connection = connection.clone();
                let mut new_port = *port;
                let new_x = (new_port.0 as i32 + dx) as usize;
                let new_y = (new_port.1 as i32 + dy) as usize;
                // Ensure the new port is within bounds
                if new_x < ports_x && new_y < ports_y {
                    new_port.0 = new_x;
                    new_port.1 = new_y;
                    new_connection.ports[port_idx] = new_port;
                    new_input.connections[conn_idx] = new_connection;
                    perturbed_cases.push(new_input);
                }
            }
        }
    }

    perturbed_cases
}

fn generate_case_group2(group_name: &str, options: &RandomGenerationOptions) {
    println!("{}",group_name);
    let cases_path = Path::new(DIR);
    let case_batch = random_cases(options, &[RouteMethod::SortByBeeline, RouteMethod::SortByShortestRoute, RouteMethod::ReSortByShortestRoute], true); // All methods should succeed

    // Perturb so that SortByBeeline doesn't pass
    let mut cases_that_pass1: Vec<(usize, RouteInput)> = Vec::new();
    for (i, (_, case_data)) in case_batch.iter().enumerate() {
        // Generate perturbed cases until the condition is met
        for input in perturbedConnections(&case_data) {
            if !has_successful_result(&input, &[RouteMethod::SortByBeeline]) &&
               all_successful_result(&input, &[RouteMethod::SortByShortestRoute, RouteMethod::ReSortByShortestRoute]) {
                cases_that_pass1.push((i, input));
            }
        }
    }

    // Perturb so that neither SortByBeeline nor SortByShortestRoute passes
    let mut cases_that_pass2: Vec<(usize, RouteInput)> = Vec::new();
    for (i, (_, case_data)) in cases_that_pass1.iter().enumerate() {
        // Generate perturbed cases until the condition is met
        for input in perturbedConnections(&case_data) {
            if !has_successful_result(&input, &[RouteMethod::SortByBeeline, RouteMethod::SortByShortestRoute]) &&
               all_successful_result(&input, &[RouteMethod::ReSortByShortestRoute]) {
                cases_that_pass2.push((i, input));
            }
        }
    }

    let mut final_cases: Vec<(String, RouteInput)> = Vec::new();
    if cases_that_pass2.len() == 0 {
        println!("No cases found that satisfy the contrastive conditions.");
        return;
    } else {
        println!("Found {} cases that satisfy the contrastive conditions.", cases_that_pass2.len());
        for (i, (parent_idx, case_data)) in cases_that_pass2.into_iter().enumerate() {
            let parent = &cases_that_pass1[parent_idx];
            let original = &case_batch[parent.0];
            let case_name = original.0.clone();
            final_cases.push((case_name.clone(),                                           original.1.clone()));
            final_cases.push((case_name.clone() + "_" + &parent_idx.to_string(),            parent.1.clone()));
            final_cases.push((case_name.clone() + "_" + &parent_idx.to_string() + "_" + &i.to_string(), case_data));
            println!("Generated contrastive case set for {}", case_name);
        }
    }

    let case_batch_path = cases_path.join(group_name);
    let _ = fs::create_dir_all(&case_batch_path);
    write_to_files(&case_batch_path, &final_cases);
}

fn setContrastive(cases: usize, silent: bool) {
    generate_case_group2(
        "Contrastive",
        &RandomGenerationOptions {
            n_cases: 10,
            n_connections: 5,
            connections_3_share: 0.1,
            connections_4_share: 0.1,
            max_relative_distance_x: 0.5,
            max_relative_distance_y: 0.5,
            use_incremental: true,
            silent,

            board_width: 15.0,
            board_height: 12.0,
            channel_width: 0.4,
            channel_spacing: 0.4,
            pitch: 1.5,
            pitch_offset_x: 3.,
            pitch_offset_y: 3.,
            port_diameter: 0.5,
            layout: Layout::Rectilinear,
        },
    )
}

fn write_to_files(path: &Path, cases: &Vec<(String, RouteInput)>) {
    for (case_name, case_data) in cases {
        let mut file_name = case_name.clone();
        file_name.push_str(".json");
        let path = path.join(file_name);
        let writer = BufWriter::new(File::create(path).expect("File open error."));
        serde_json::to_writer_pretty(
            writer,
            &serde_json::to_value(case_data).expect("Serialization error."),
        )
        .expect("File write error.");
    }
}

struct RandomPortConnectionsOptions {
    n_connections_2: usize,
    n_connections_3: usize,
    n_connections_4: usize,
    ports_x: usize,
    ports_y: usize,
    max_relative_distance_x: f64,
    max_relative_distance_y: f64,
}

fn random_port_connection(
    ports: usize,
    options: &RandomPortConnectionsOptions,
    occupied_ports: &Vec<(usize, usize)>,
) -> Vec<(usize, usize)> {
    let mut rng = rand::rng();

    let mut candidates = Vec::new();

    while candidates.len() < ports {
        let mut candidate: Option<(usize, usize)> = None;
        while candidate.is_none()
            || candidates.iter().any(|c: &(usize, usize)| {
                c.0.abs_diff(candidate.unwrap().0) as f64 / options.ports_x as f64
                    > options.max_relative_distance_x
                    || c.1.abs_diff(candidate.unwrap().1) as f64 / options.ports_y as f64
                        > options.max_relative_distance_y
            })
        {
            let port = loop {
                let port = (
                    rng.random_range(0..options.ports_x),
                    rng.random_range(0..options.ports_y),
                );
                if occupied_ports.contains(&port) || candidates.contains(&port) {
                    continue;
                } else {
                    break port;
                }
            };
            candidate = Some(port);
        }
        let p = candidate.unwrap();
        candidates.push(p);
    }

    candidates
}

fn random_port_connections(
    options: &RandomPortConnectionsOptions,
) -> Vec<RouteInputConnection> {
    let total_connections =
        options.n_connections_2 + options.n_connections_3 + options.n_connections_4;
    let mut occupied = Vec::new();
    (0..total_connections)
        .map(|i| {
            let ports = if i < options.n_connections_4 {
                4
            } else if i < options.n_connections_3 + options.n_connections_4 {
                3
            } else {
                2
            };
            let connection = random_port_connection(ports, &options, &occupied);
            connection.iter().for_each(|c| occupied.push(*c));
            RouteInputConnection {
                id: i as ConnectionID, 
                ports: connection,
                branch_port: None,
                desired_length: None
            }
        })
        .collect()
}

fn random_port_connections_incremental(
    options: &RandomPortConnectionsOptions,
    is_valid: impl Fn(&Vec<RouteInputConnection>) -> bool,
    tries_per_connection: usize,
) -> Result<Vec<RouteInputConnection>, ()> {
    let total_connections =
        options.n_connections_2 + options.n_connections_3 + options.n_connections_4;
    let mut occupied = Vec::new();
    let mut connections = Vec::new();
    for i in 0..total_connections {
        let ports = if i < options.n_connections_4 {
            4
        } else if i < options.n_connections_3 + options.n_connections_4 {
            3
        } else {
            2
        };
        for j in 0..tries_per_connection {
            let connection = random_port_connection(ports, &options, &mut occupied);
            connections.push(RouteInputConnection {
                id: i as ConnectionID,
                ports: connection.clone(),
                branch_port: None,
                desired_length: None
            });
            let is_valid = is_valid(&connections);
            if !is_valid {
                if j == tries_per_connection - 1 {
                    return Err(());
                }
                connections.pop();
            } else {
                connection.iter().for_each(|c| occupied.push(*c));
                break;
            }
        }
    }
    Ok(connections)
}

struct RandomGenerationOptions {
    n_cases: usize,
    n_connections: usize,
    connections_3_share: f64,
    connections_4_share: f64,
    max_relative_distance_x: f64,
    max_relative_distance_y: f64,
    use_incremental: bool,
    silent: bool,

    board_width: f64,
    board_height: f64,
    channel_width: f64,
    channel_spacing: f64,
    pitch: f64,
    pitch_offset_x: f64,
    pitch_offset_y: f64,
    port_diameter: f64,
    layout: Layout,
}

fn random_cases(options: &RandomGenerationOptions, methods: &[RouteMethod], require_success_all: bool) -> Vec<(String, RouteInput)> {
    let &RandomGenerationOptions {
        n_connections,
        n_cases,
        board_width,
        board_height,
        pitch,
        pitch_offset_x,
        pitch_offset_y,
        port_diameter,
        channel_width,
        channel_spacing,
        layout,
        use_incremental,
        silent,
        ..
    } = options;
    let incremental_tries_per_connection = 4 * f64::ceil(f64::sqrt(n_connections as f64)) as usize;

    let n_connections_4 = f64::floor(options.connections_4_share * n_connections as f64) as usize;
    let n_connections_3 = f64::floor(options.connections_3_share * n_connections as f64) as usize;
    let n_connections_2 = n_connections - n_connections_3 - n_connections_4;

    let ComputePortsOutput { ports_x, ports_y } = compute_ports(ComputePortsInput {
        board_width,
        board_height,
        pitch,
        pitch_offset_x,
        pitch_offset_y,
    });

    let options = RandomPortConnectionsOptions {
        n_connections_2,
        n_connections_3,
        n_connections_4,
        ports_x,
        ports_y,
        max_relative_distance_x: options.max_relative_distance_x,
        max_relative_distance_y: options.max_relative_distance_y,
    };

    let mut cases = Vec::new();

    let success_check = if require_success_all { all_successful_result }
                        else { has_successful_result };
    for i in 0..usize::MAX {
        if !silent {
            if i > 0 {
                print!("\r");
            }
            print!("Round {}. Found: {}.", i, cases.len());
            std::io::stdout().flush().unwrap();
            if cases.len() >= n_cases {
                println!("{} cases generated in {} tries.", n_cases, i);
                break;
            }
        }

        let connections = if use_incremental {
            let r = random_port_connections_incremental(
                &options,
                |connections| {
                    success_check(&RouteInput {
                        board_width,
                        board_height,
                        pitch,
                        pitch_offset_x,
                        pitch_offset_y,
                        port_diameter,
                        channel_width,
                        channel_spacing,
                        layout,
                        max_ports: MAX_PORTS,
                        connections: connections.clone(),
                    }, methods)
                },
                incremental_tries_per_connection,
            );
            match r {
                Ok(v) => v,
                Err(_) => continue,
            }
        } else {
            random_port_connections(&options)
        };

        let input = RouteInput {
            board_width,
            board_height,
            pitch,
            pitch_offset_x,
            pitch_offset_y,
            port_diameter,
            channel_width,
            channel_spacing,
            layout,
            max_ports: MAX_PORTS,
            connections,
        };

        if success_check(&input, methods) {
            cases.push((nanoid!(), input));
        }

        if cases.len() == n_cases {
            break;
        }
    }

    if !silent {
        println!("\n");
        println!("Generated {} cases.", n_cases);
    }
    cases
}

fn has_successful_result(input: &RouteInput, methods: &[RouteMethod]) -> bool {
    for m in methods {
        if route_with_method(&input, m).is_ok() {
            return true;
        }
    }
    return false;
}

fn all_successful_result(input: &RouteInput, methods: &[RouteMethod]) -> bool {
    for m in methods {
        if route_with_method(&input, m).is_err() {
            return false;
        }
    }
    return true;
}
