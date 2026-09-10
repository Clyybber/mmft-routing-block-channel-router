use core::f64;
use serde::{Deserialize, Serialize};
use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet, VecDeque},
    iter::zip,
};

use crate::graph_search::{a_star, AStarNode};
use crate::desired_star::{desired_star, DStarNode};

/*
use rand::Rng;
use rand::rngs::SmallRng;
use rand::SeedableRng;
*/

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RouteInput {
    pub channel_width: f64,
    pub channel_spacing: f64,
    pub layout: Layout,
    pub board_width: f64,
    pub board_height: f64,
    pub pitch: f64,
    pub pitch_offset_x: f64,
    pub pitch_offset_y: f64,
    pub port_diameter: f64,
    pub max_ports: usize,
    pub connections: RouteInputConnections,
}

pub type ConnectionID = usize;
pub type RouteInputConnections = Vec<RouteInputConnection>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteInputConnection {
    pub id: ConnectionID, 
    pub ports: Vec<Port>,
    pub branch_port: Option<Port>,
    pub desired_length: Option<f64>
}
pub type Port = (usize, usize);

#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
pub enum Layout {
    Rectilinear,
    Octilinear,
}

pub type BoardRouterOutput = Result<BoardRouterOutputBoard, BoardRouterOutputError>;

#[derive(Debug, Serialize, Deserialize)]
pub enum BoardRouterOutputError {
    NoInputConnections,
    PartialResult(BoardRouterOutputBoard),
    NoConnectionsFound,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BoardRouterOutputBoard {
    pub connections: Vec<BoardRouterOutputConnection>, // this is the output -- a vector of the channel connections on the routing board
}

pub type BoardRouterOutputConnection = (ConnectionID, Vec<Channel>); // tuple of connection ID (unsigned integer) and channel(s), the channel consists of a vector of points

pub type Channel = Vec<Point>;

pub type Point = [f64; 2]; // a point in 2D (x, y)

#[derive(Debug, Clone)]
struct GridNode {
    connection: Option<ConnectionID>,
    blocked: bool,
}

#[inline]
fn left_if_exists(v: (usize, usize)) -> Option<((usize, usize), f64)> {
    if 0 <= v.0 as isize - 1 {
        Some(((v.0 - 1, v.1), 1.0))
    } else {
        None
    }
}

#[inline]
fn right_if_exists(v: (usize, usize), x_upper: usize) -> Option<((usize, usize), f64)> {
    if v.0 + 1 < x_upper {
        Some(((v.0 + 1, v.1), 1.0))
    } else {
        None
    }
}

#[inline]
fn up_if_exists(v: (usize, usize)) -> Option<((usize, usize), f64)> {
    if 0 <= v.1 as isize - 1 {
        Some(((v.0, v.1 - 1), 1.0))
    } else {
        None
    }
}

#[inline]
fn down_if_exists(v: (usize, usize), y_upper: usize) -> Option<((usize, usize), f64)> {
    if v.1 + 1 < y_upper {
        Some(((v.0, v.1 + 1), 1.0))
    } else {
        None
    }
}

#[inline]
fn left_up_if_exists(v: (usize, usize)) -> Option<((usize, usize), f64)> {
    if 0 <= v.0 as isize - 1 && 0 <= v.1 as isize - 1 {
        Some(((v.0 - 1, v.1 - 1), f64::consts::SQRT_2))
    } else {
        None
    }
}

#[inline]
fn left_down_if_exists(v: (usize, usize), y_upper: usize) -> Option<((usize, usize), f64)> {
    if 0 <= v.0 as isize - 1 && v.1 + 1 < y_upper {
        Some(((v.0 - 1, v.1 + 1), f64::consts::SQRT_2))
    } else {
        None
    }
}

#[inline]
fn right_up_if_exists(v: (usize, usize), x_upper: usize) -> Option<((usize, usize), f64)> {
    if v.0 + 1 < x_upper && 0 <= v.1 as isize - 1 {
        Some(((v.0 + 1, v.1 - 1), f64::consts::SQRT_2))
    } else {
        None
    }
}

#[inline]
fn right_down_if_exists(
    v: (usize, usize),
    x_upper: usize,
    y_upper: usize,
) -> Option<((usize, usize), f64)> {
    if v.0 + 1 < x_upper && v.1 + 1 < y_upper {
        Some(((v.0 + 1, v.1 + 1), f64::consts::SQRT_2))
    } else {
        None
    }
}

fn neighbors(c: (usize, usize), cells_x: usize, cells_y: usize) -> Vec<((usize, usize), f64)> {
    let n = [
        right_if_exists(c, cells_x),
        up_if_exists(c),
        left_if_exists(c),
        down_if_exists(c, cells_y),
        right_up_if_exists(c, cells_x),
        left_up_if_exists(c),
        left_down_if_exists(c, cells_y),
        right_down_if_exists(c, cells_x, cells_y),
    ];
    n.into_iter()
        .filter_map(|e| if e.is_some() { e } else { None })
        .collect()
}

#[inline]
fn compute_extra_node(
    nodes: &[GridNode],
    ports: &[Port],
    cells_x: usize,
    cells_y: usize,
    port_cell: impl Fn(&(usize, usize)) -> (usize, usize)
) -> Option<(usize, usize)> {
    // Compute centroid
    let s = ports.iter().copied().fold((0, 0), |a, p| {
        let (port_cell_x, port_cell_y) = port_cell(&p);
        (
            a.0 + port_cell_x,
            a.1 + port_cell_y,
        )
    });
    let center = (s.0 / ports.len(), s.1 / ports.len());

    let mut open = VecDeque::from([center.0 * cells_y + center.1]);
    let mut closed = HashSet::<usize>::new();

    loop {
        let e = open.pop_front();
        if let Some(candidate) = e {
            if !closed.contains(&candidate) {
                closed.insert(candidate);
                let candidate_indices = (candidate / cells_y, candidate % cells_y);
                let neighbors = neighbors(candidate_indices, cells_x, cells_y);
                let mut ring = Vec::from_iter(neighbors.iter());
                let candidate_cell = &(candidate_indices, 0.);
                ring.push(candidate_cell);

                // Check if neighbors are already occupied by ports or multi-connection joints
                let unoccupied = ring.iter().all(|n| {
                    let node = &nodes[n.0 .0 * cells_y + n.0 .1];
                    let n_connection = node.connection;

                    return n_connection.is_none() && !node.blocked;
                });

                if unoccupied {
                    return Some(candidate_indices);
                }

                neighbors
                    .into_iter()
                    .for_each(|n| open.push_back(n.0 .0 * cells_y + n.0 .1));
            }
        } else {
            break;
        }
    }
    None
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ComputePortsInput {
    pub board_width: f64,
    pub board_height: f64,
    pub pitch: f64,
    pub pitch_offset_x: f64,
    pub pitch_offset_y: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ComputePortsOutput {
    pub ports_x: usize,
    pub ports_y: usize,
}

pub fn compute_ports(
    ComputePortsInput {
        board_width,
        board_height,
        pitch,
        pitch_offset_x,
        pitch_offset_y,
    }: ComputePortsInput,
) -> ComputePortsOutput {
    let ports_x = ((board_width - 2. * pitch_offset_x) / pitch).floor() as usize + 1;
    let ports_y = ((board_height - 2. * pitch_offset_y) / pitch).floor() as usize + 1;
    return ComputePortsOutput { ports_x, ports_y };
}

#[derive(Debug)]
enum RoutingConnection {
    PortToPort(PortToPort),
    StarBranch(StarBranch),
}

#[derive(Debug)]
struct PortToPort {
    connection: ConnectionID,
    from_cell: (usize, usize),
    to_cell: (usize, usize),
    desired_length: Option<f64>
}

#[derive(Debug)]
// 2-port connections with a branch_port are also regarded as two StarBranch'es
struct StarBranch {
    connection: ConnectionID,
    from_cell: Option<(usize, usize)>,
    to_cell: (usize, usize),
    num_branches: usize,
}

#[derive(PartialEq, Eq, Hash, Debug)]
pub enum RouteMethod {
    SortByBeeline,
    SortByShortestRoute,
    ReSortByShortestRoute,
}

use web_sys::console;
macro_rules! wasm_print {
    ($($arg:tt)*) => {{
        // Build a String using Rust formatting
        let msg = format!($($arg)*);
        // Log to the browser console
        console::log_1(&msg.into());
    }};
}

pub fn route(input: &RouteInput) -> BoardRouterOutput {
    //wasm_print!("{:?}", input);
    route_with_method(input, &RouteMethod::SortByShortestRoute)
}

pub fn route_with_method(input: &RouteInput, method: &RouteMethod) -> BoardRouterOutput {
    let channel_distance = input.channel_width + input.channel_spacing;
    let cells_per_pitch = (input.pitch / channel_distance).floor() as usize;
    let cell_size = input.pitch / (cells_per_pitch as f64);
    let half_cell_size = cell_size / 2.;
    let ComputePortsOutput { ports_x, ports_y } = compute_ports(ComputePortsInput {
        board_width: input.board_width,
        board_height: input.board_height,
        pitch: input.pitch,
        pitch_offset_x: input.pitch_offset_x,
        pitch_offset_y: input.pitch_offset_y,
    });
    let main_grid_cells_x = ports_x * cells_per_pitch + (1 - cells_per_pitch % 2);
    let main_grid_cells_y = ports_y * cells_per_pitch + (1 - cells_per_pitch % 2);

    let half_spacing = input.channel_spacing / 2.;
    let pre_remaining_x = input.pitch_offset_x
        - ((cells_per_pitch / 2) as f64) * cell_size
        - half_cell_size
        - half_spacing;
    let pre_offset_cells_x = ((pre_remaining_x / cell_size).max(0.)).floor() as usize;

    let pre_remaining_y = input.pitch_offset_y
        - ((cells_per_pitch / 2) as f64) * cell_size
        - half_cell_size
        - half_spacing;
    let pre_offset_cells_y = ((pre_remaining_y / cell_size).max(0.)).floor() as usize;

    let post_remaining_x = input.pitch_offset_x
        - ((cells_per_pitch / 2) as f64) * cell_size
        - half_cell_size
        - half_spacing;
    let post_offset_cells_x = ((post_remaining_x / cell_size).max(0.)).floor() as usize;

    let post_remaining_y = input.pitch_offset_y
        - ((cells_per_pitch / 2) as f64) * cell_size
        - half_cell_size
        - half_spacing;
    let post_offset_cells_y = ((post_remaining_y / cell_size).max(0.)).floor() as usize;

    let cells_x = main_grid_cells_x + pre_offset_cells_x + post_offset_cells_x;
    let cells_y = main_grid_cells_y + pre_offset_cells_y + post_offset_cells_y;

    let cell_offset_x = input.pitch_offset_x
        - ((cells_per_pitch / 2) as f64) * cell_size
        - pre_offset_cells_x as f64 * cell_size;
    let cell_offset_y = input.pitch_offset_y
        - ((cells_per_pitch / 2) as f64) * cell_size
        - pre_offset_cells_y as f64 * cell_size;

    let port_cell = |port: &Port| {
        let cell_x = (cells_per_pitch / 2) + cells_per_pitch * port.0 + pre_offset_cells_x;
        let cell_y = (cells_per_pitch / 2) + cells_per_pitch * port.1 + pre_offset_cells_y;
        (cell_x, cell_y)
    };

    let port_radius = input.port_diameter / 2.;
    let port_influence_radius = port_radius + input.channel_spacing + input.channel_width / 2.;
    let box_size = (port_influence_radius / cell_size).ceil();

    let mut nodes = Vec::<GridNode>::with_capacity(cells_x * cells_y);

    // Generate routing nodes/cells
    for _ in 0..cells_x {
        for _ in 0..cells_y {
            nodes.push(GridNode {
                connection: None,
                blocked: false,
            });
        }
    }

    let input_connections = input
        .connections
        .to_vec()
        .into_iter()
        .collect::<Vec<RouteInputConnection>>();

    // Reserve cells at and around used ports for the corresponding connection only (prevent other connections from crossing foreign ports)
    for input_connection in input_connections.iter() {
        let RouteInputConnection { id: c_id, ports, .. } = input_connection;
        for port in ports {
            let (cell_x, cell_y) = port_cell(port);

            let node_position = (
                cell_offset_x + cell_x as f64 * cell_size,
                cell_offset_y + cell_y as f64 * cell_size,
            );

            for box_x in usize::saturating_sub(cell_x, box_size as usize)
                ..(cell_x + 1 + box_size as usize).clamp(0, cells_x)
            {
                for box_y in usize::saturating_sub(cell_y, box_size as usize)
                    ..(cell_y + 1 + box_size as usize).clamp(0, cells_y)
                {
                    let box_node_position = (
                        cell_offset_x + box_x as f64 * cell_size,
                        cell_offset_y + box_y as f64 * cell_size,
                    );
                    let distance = f64::hypot(
                        box_node_position.0 - node_position.0,
                        box_node_position.1 - node_position.1,
                    );
                    if distance < port_influence_radius {
                        let node = &mut nodes[box_x * cells_y + box_y];
                        // If the cell is already reserved for another connection (e.g., ports close to each other), no connection can be routed through this cell
                        if node.connection.is_none()
                            || (node.connection.is_some() && node.connection.unwrap() == *c_id)
                        {
                            node.connection = Some(*c_id);
                        } else {
                            nodes[box_x * cells_y + box_y].blocked = true;
                        }
                    }
                }
            }
        }
    }

    let mut join_nodes = HashMap::<ConnectionID, (usize, usize)>::new();

    for input_connection in input_connections.iter() {
        let RouteInputConnection { id: c_id, ports, branch_port, .. } = input_connection;
        if ports.len() > 2 {
            // there are more than 2 nodes connected, so we connect them in a star like structure
            // define the center node
            let center_node = if branch_port.is_some() {
                Some(port_cell(&branch_port.unwrap()))
            } else {
                compute_extra_node(&nodes, ports, cells_x, cells_y, port_cell)
            };

            if let Some(node) = center_node {
                let id = node.0 * cells_y + node.1;
                nodes[id].connection = Some(*c_id);
                join_nodes.insert(*c_id, node);
            }
        } else {
            if branch_port.is_some() {
                let node = port_cell(&branch_port.unwrap());
                let id = node.0 * cells_y + node.1;
                nodes[id].connection = Some(*c_id);
                join_nodes.insert(*c_id, node);
            }
        }
    }

    // Translate input routing connections into internal routing connection structs:
    let mut routing_connections = Vec::new();
    for input_connection in input_connections.iter() {
        let RouteInputConnection { id: c_id, ports, desired_length, .. } = input_connection;
        if ports.len() == 2 {
            if join_nodes.contains_key(c_id) {
                routing_connections.push(RoutingConnection::StarBranch(StarBranch {
                    connection: *c_id,
                    from_cell: join_nodes.get(&c_id).copied(),
                    to_cell: port_cell(&ports[0]),
                    num_branches: ports.len(),
                }));

                routing_connections.push(RoutingConnection::StarBranch(StarBranch {
                    connection: *c_id,
                    from_cell: join_nodes.get(&c_id).copied(),
                    to_cell: port_cell(&ports[1]),
                    num_branches: ports.len(),
                }));
            } else {
                routing_connections.push(RoutingConnection::PortToPort(PortToPort {
                    connection: *c_id,
                    from_cell: port_cell(&ports[0]),
                    to_cell: port_cell(&ports[1]),
                    desired_length: *desired_length //Some(16.0 * cell_size) // TODO: scale or not scale?
                }));
            }
        } else if ports.len() > 2 {
            // TODO: Star topology without specified branching point,
            // rest of the code doesn't really handle them and skips them,
            // so why even add them here?
            for port in ports.iter() {
                routing_connections.push(RoutingConnection::StarBranch(StarBranch {
                    connection: *c_id,
                    from_cell: join_nodes.get(&c_id).copied(),
                    to_cell: port_cell(port),
                    num_branches: ports.len(),
                }));
            }
        } else {
            panic!()
        }
    }
    let n_routing_connections = routing_connections.len();

    let mut output_connections = Vec::<BoardRouterOutputConnection>::new();

    if routing_connections.len() == 0 {
        return Err(BoardRouterOutputError::NoInputConnections);
    }
/*
    // Block some nodes
    let mut rng = SmallRng::seed_from_u64(1);
    let num_obstacles = 2;
    for _ in 0..num_obstacles {
        let x = rng.gen_range(0..cells_x);
        let y = rng.gen_range(0..cells_y);
        let idx = x * cells_y + y;
        // Only block if not reserved for a connection
        if nodes[idx].connection.is_none() && !nodes[idx].blocked {
            nodes[idx].blocked = true;
        }
        // Try to grow the blockage a bit
        for _ in 0..rng.gen_range(0..3) {
            let direction = rng.gen_range(0..4);
            let (nx, ny) = match direction {
                0 => (x.wrapping_sub(1), y),     // left
                1 => (x + 1, y),                 // right
                2 => (x, y.wrapping_sub(1)),     // up
                3 => (x, y + 1),                 // down
                _ => (x, y),
            };
            if nx < cells_x && ny < cells_y {
                let nidx = nx * cells_y + ny;
                if nodes[nidx].connection.is_none() && !nodes[nidx].blocked {
                    nodes[nidx].blocked = true;
                }
            }
        }
    }
*/
    let mut succesful_routings = 0;

    // for y in 0..cells_y {
    //     for x in 0..cells_x {
    //         let idx = x * cells_y + y;
    //         if nodes[idx].connection.is_some() {
    //             print!("o");
    //         } else if nodes[idx].blocked {
    //             print!("#");
    //         } else {
    //             print!(".");
    //         }
    //     }
    //     println!("");
    // }

    //pub struct ConflictSets { }

    #[inline]
    fn beeline_distance(c: &RoutingConnection) -> f64 {
        let (cdx, cdy) = match c {
            RoutingConnection::PortToPort(c) => (
                usize::abs_diff(c.from_cell.0, c.to_cell.0),
                usize::abs_diff(c.from_cell.1, c.to_cell.1)),
            RoutingConnection::StarBranch(c) => (
                usize::abs_diff(c.from_cell.unwrap().0, c.to_cell.0),
                usize::abs_diff(c.from_cell.unwrap().1, c.to_cell.1))
        };
        return f64::hypot(cdx as f64, cdy as f64);
    }

    // Sorts connections coarsely by multi-connections
    fn cmp_connections_coarse(a: &RoutingConnection, b: &RoutingConnection) -> Ordering {
        match (a, b) {
            (RoutingConnection::PortToPort(_), RoutingConnection::PortToPort(_)) => Ordering::Equal,
            (RoutingConnection::PortToPort(_), RoutingConnection::StarBranch(_)) => Ordering::Greater, // TODO: should star branches really be routed BEFORE p2p ???
            (RoutingConnection::StarBranch(_), RoutingConnection::PortToPort(_)) => Ordering::Less,
            (RoutingConnection::StarBranch(a_star_branch), RoutingConnection::StarBranch(b_star_branch)) => usize::cmp(&a_star_branch.num_branches, &b_star_branch.num_branches)
        }
    }
    // Puts detours last
    fn cmp_connections_detour(a: &RoutingConnection, b: &RoutingConnection) -> Ordering {
        match (has_desired_length(a), has_desired_length(b)) {
            (false, true) => Ordering::Less,
            (true ,false) => Ordering::Greater,
            _ => Ordering::Equal,
        }
    }

    // Sort connections by multi-connections and the beeline/direct distance, ascending
    // Even when using other methods/metrics, sort by beeline distance first to serve as tie-breaker:
    // Using stable sorting we can divide the sorting into stages:
    // First sort by beeline distance (weakest metric)
    // Then sort by routed distance/desired length
    // Then finally sort everything by multi-connectionality (strongest metric)
    // Then finally sort everything by detourness (detours go last)

    routing_connections.sort_by(|a, b| f64::partial_cmp(&beeline_distance(a), &beeline_distance(b)).unwrap());
    routing_connections.sort_by(cmp_connections_coarse);

    let mut cost_map = vec![0.0; cells_x * cells_y];
    let mut empty_cost_map = vec![0.0; cells_x * cells_y]; // So that detour cost map additions don't influence each others routing TODO: Alternatively let them influence each other
    // PRELIMINARY ROUTING PHASE: this apparently needs a mut annotation to mutate the cost_map
    let mut sort_by_route = |conns: Vec<RoutingConnection>, nodes: &[GridNode]| -> Vec<RoutingConnection> {

        // Either route single connection as short as possible and then check desired length against it
        // or route with desired length from the start. Here we try the former:
        let with_preliminary: Vec<_> = conns.iter().map(|c| route_single_connection(&c, cells_x, cells_y, &nodes, input, true, &empty_cost_map) ).collect();

        // Calculate route lengths and remove desired_length if no actual detour
        let mut with_metric: Vec<_> = zip(conns, with_preliminary).map(|(routing_connection, routed_channel)| {
            if let Some(path) = routed_channel {
                // Maybe another useful metric would be the occupied/blocked nodes? This would be roughly proportional to channel length (this metric)
                // but for detours we could add a scaling factor instead of doing all detours at last? But then detours aren't constrained to their potentially
                // enclosed space anymore. Maybe this scaling factor only for sorting the detours themselves? But then the detour length instead of that factor seems better
                // and is what is currently done.
                let lower_bound = channel_length(&to_channel(&path, cells_y, cell_offset_x, cell_offset_y, cell_size));
                if let Some(desired) = get_desired_length(&routing_connection) {
                    if desired < lower_bound {
                        println!("Warning: Desired length impossible {} < {}", desired, lower_bound);
                        // Not really a request for a detour, so we remove desired_length. TODO: maybe just use an additional bool metric?
                        let mut routing_connection_adapted = routing_connection;
                        rem_desired_length(&mut routing_connection_adapted);
                        return (routing_connection_adapted, lower_bound);
                    } else {
                        // Add the shortest path widened by the ratio of desired/shortest length to the cost map to incentivize leaving space
                        // for possibly required meanderings TODO: During routing of the detour, shouldn't the cost map exclude the own path?
                        add_path_to_cost_map(&path, &mut cost_map, cells_x, cells_y, desired / lower_bound); // TODO: check scaling

                        for y in 0..cells_y {
                            for x in 0..cells_x {
                                let idx = x * cells_y + y;
                                if true { print!("{:2.0}", cost_map[idx]); } else
                                if nodes[idx].connection.is_some() {
                                    print!("o");
                                } else if nodes[idx].blocked {
                                    print!("#");
                                } else {
                                    print!(".");
                                }
                            }
                            println!("");
                        }

                        return (routing_connection, desired);
                    }
                } else { return (routing_connection, lower_bound); }
            } else { return (routing_connection, 0.0); } // 0.0: fail early, f64::INFINITY: more complete partial results
        }).collect();

        with_metric.sort_by(|(_, al), (_, bl)| f64::partial_cmp(al, bl).unwrap());
        let mut result: Vec<_> = with_metric.into_iter().map(|(conn, _)| conn).collect();
        // The other sorts are also here so we don't have to call them manually for resorting
        result.sort_by(cmp_connections_coarse);
        result.sort_by(cmp_connections_detour);
        return result;
    };

    match method {
        RouteMethod::SortByShortestRoute => {
            routing_connections = sort_by_route(routing_connections, &nodes);
        }
        RouteMethod::SortByBeeline | RouteMethod::ReSortByShortestRoute => {
            // No need to sort again for shortest beeline, and for ReSort, we sort in the loop anyways
        }
    }

    // Route connections sequentially
    for i in 0..routing_connections.len() {

        match method {
            RouteMethod::ReSortByShortestRoute => {
                let remaining_connections: Vec<_> = routing_connections.drain(i..).collect();
                // TODO: Commented out for now as it influences cost map routing_connections.extend( sort_by_route(remaining_connections, &nodes) );
            }
            _ => {}
        }

        let routing_connection = &routing_connections[i];
        let result = route_single_connection(&routing_connection, cells_x, cells_y, &nodes, input, false, &cost_map);
        println!("Result {:?}", result);
        if let Some(path) = result {
            // Block the cells of the resulting path so that no subsequent routings can interfere with it.
            // block_cells_wide has been subsumed by cost_map approach
            /* if has_desired_length(routing_connection) {
                block_cells_wide(&path, &mut nodes, cells_x, cells_y, 1); // Block wide path to make space for potential meanderings
            } else */
            {
                block_cells(&path, &mut nodes);
            }
            let channel = to_channel(&path, cells_y, cell_offset_x, cell_offset_y, cell_size);
            println!("Result Channel {:?}", channel);
            //println!("Length: {}", channel_length(&channel));
            println!("DEBUG: Desired length  {:?} and {}", get_desired_length(routing_connection), channel_length(&channel));
            add_to_output(&routing_connection, channel, &mut output_connections);
            succesful_routings += 1;
        }
        println!("After {:?}", routing_connection);
        for y in 0..cells_y {
            for x in 0..cells_x {
                let idx = x * cells_y + y;
                //if true { print!("{:2}", idx); } else
                if nodes[idx].connection.is_some() {
                    print!("o");
                } else if nodes[idx].blocked {
                    print!("#");
                } else {
                    print!(".");
                }
            }
            println!("");
        }

    }

    let output = BoardRouterOutputBoard {
        connections: output_connections,
    };

    if succesful_routings == 0 {
        Err(BoardRouterOutputError::NoConnectionsFound)
    } else if succesful_routings == n_routing_connections {
        Ok(output)
    } else {
        Err(BoardRouterOutputError::PartialResult(output))
    }
}


fn route_single_connection(
    routing_connection: &RoutingConnection, cells_x: usize, cells_y: usize, nodes: &[GridNode],
    input: &RouteInput, ignore_desired_length: bool, cost_map: &[f64]) -> Option<VecDeque<(usize, Option<usize>)>>
{
    let (c_id, ax, ay, bx, by);

    match &routing_connection {
        RoutingConnection::PortToPort(port_to_port) => {
            c_id = port_to_port.connection;
            (ax, ay) = port_to_port.from_cell;
            (bx, by) = port_to_port.to_cell;
        }
        RoutingConnection::StarBranch(star_branch) => {
            c_id = star_branch.connection;
            if star_branch.from_cell.is_some() {
                (ax, ay) = star_branch.from_cell.unwrap();
                (bx, by) = star_branch.to_cell;
            } else {
                return None;
            }
        }
    }

    let start_node_id = ax * cells_y + ay;
    let target_node_id = bx * cells_y + by;
    let (target_node_ix, target_node_iy) = (bx, by);

    // Setup successor cell functions for rectilinear, octilinear, etc; Since they capture some variables (e.g., cells_x/y), they need to be defined here.
    let rectilinear = |a_node: &(usize, Option<usize>)| -> Vec<((usize, Option<usize>), f64)> {
        let current = a_node.0;
        let (nix, niy) = (current / cells_y, current % cells_y);
        let options = match a_node.1 {
            Some(previous) => {
                let (pix, piy) = (previous / cells_y, previous % cells_y);
                if pix < nix {
                    Vec::from([
                        up_if_exists((nix, niy)),
                        down_if_exists((nix, niy), cells_y),
                        right_if_exists((nix, niy), cells_x),
                    ])
                } else if pix > nix {
                    Vec::from([
                        up_if_exists((nix, niy)),
                        down_if_exists((nix, niy), cells_y),
                        left_if_exists((nix, niy)),
                    ])
                } else if piy < niy {
                    Vec::from([
                        down_if_exists((nix, niy), cells_y),
                        left_if_exists((nix, niy)),
                        right_if_exists((nix, niy), cells_x),
                    ])
                } else if piy > niy {
                    Vec::from([
                        up_if_exists((nix, niy)),
                        left_if_exists((nix, niy)),
                        right_if_exists((nix, niy), cells_x),
                    ])
                } else {
                    panic!()
                }
            }
            None => Vec::from([
                down_if_exists((nix, niy), cells_y),
                up_if_exists((nix, niy)),
                left_if_exists((nix, niy)),
                right_if_exists((nix, niy), cells_x),
            ]),
        };

        // Check whether the cell can be reached (is unblocked)
        options
            .into_iter()
            .filter_map(|o| -> Option<((usize, Option<usize>), f64)> {
                match o {
                    Some(((x, y), c)) => {
                        let cell_id = x * cells_y + y;
                        let node = &nodes[cell_id];
                        if node.blocked {
                            return None;
                        }
                        if let Some(c) = node.connection {
                            if c != c_id {
                                return None;
                            }
                        }
                        // Add the cost map factor:
                        Some(((cell_id, Some(current)), c + cost_map[cell_id]))
                    }
                    _ => None,
                }
            })
            .collect()
    };

    let octilinear = |a_node: &(usize, Option<usize>)| -> Vec<((usize, Option<usize>), f64)> {
        let current = a_node.0;
        let (nix, niy) = (current / cells_y, current % cells_y);
        let options = match a_node.1 {
            Some(previous) => {
                let (pix, piy) = (previous / cells_y, previous % cells_y);
                if pix < nix {
                    if piy < niy {
                        Vec::from([
                            down_if_exists((nix, niy), cells_y),
                            right_down_if_exists((nix, niy), cells_x, cells_y),
                            right_if_exists((nix, niy), cells_x),
                        ])
                    } else if piy > niy {
                        Vec::from([
                            up_if_exists((nix, niy)),
                            right_up_if_exists((nix, niy), cells_x),
                            right_if_exists((nix, niy), cells_x),
                        ])
                    } else {
                        Vec::from([
                            right_up_if_exists((nix, niy), cells_x),
                            right_down_if_exists((nix, niy), cells_x, cells_y),
                            right_if_exists((nix, niy), cells_x),
                        ])
                    }
                } else if pix > nix {
                    if piy < niy {
                        Vec::from([
                            down_if_exists((nix, niy), cells_y),
                            left_down_if_exists((nix, niy), cells_y),
                            left_if_exists((nix, niy)),
                        ])
                    } else if piy > niy {
                        Vec::from([
                            up_if_exists((nix, niy)),
                            left_up_if_exists((nix, niy)),
                            left_if_exists((nix, niy)),
                        ])
                    } else {
                        Vec::from([
                            left_up_if_exists((nix, niy)),
                            left_down_if_exists((nix, niy), cells_y),
                            left_if_exists((nix, niy)),
                        ])
                    }
                } else if piy < niy {
                    Vec::from([
                        down_if_exists((nix, niy), cells_y),
                        left_down_if_exists((nix, niy), cells_y),
                        right_down_if_exists((nix, niy), cells_x, cells_y),
                    ])
                } else if piy > niy {
                    Vec::from([
                        up_if_exists((nix, niy)),
                        left_up_if_exists((nix, niy)),
                        right_up_if_exists((nix, niy), cells_x),
                    ])
                } else {
                    panic!()
                }
            }
            None => Vec::from([
                down_if_exists((nix, niy), cells_y),
                left_down_if_exists((nix, niy), cells_y),
                right_down_if_exists((nix, niy), cells_x, cells_y),
                up_if_exists((nix, niy)),
                left_up_if_exists((nix, niy)),
                right_up_if_exists((nix, niy), cells_x),
                left_if_exists((nix, niy)),
                right_if_exists((nix, niy), cells_x),
            ]),
        };

        // Check whether the cell can be reached (is unblocked, and for diagonal connections, diagonal neighbors are unblocked)
        options
            .into_iter()
            .filter_map(|o| -> Option<((usize, Option<usize>), f64)> {
                match o {
                    Some(((x, y), c)) => {
                        let cell_id = x * cells_y + y;
                        let node = &nodes[cell_id];
                        if node.blocked {
                            return None;
                        }
                        if let Some(c) = node.connection {
                            if c != c_id {
                                return None;
                            }
                        }
                        if nix != x && niy != y {
                            let block_a_id = nix * cells_y + y;
                            let node_a = &nodes[block_a_id];
                            if node_a.blocked {
                                return None;
                            }
                            if let Some(c) = node_a.connection {
                                if c != c_id {
                                    return None;
                                }
                            }

                            let block_b_id = x * cells_y + niy;
                            let node_b = &nodes[block_b_id];
                            if node_b.blocked {
                                return None;
                            }
                            if let Some(c) = node_b.connection {
                                if c != c_id {
                                    return None;
                                }
                            }
                        }
                        // Add the cost map factor:
                        Some(((cell_id, Some(current)), c + cost_map[cell_id]))
                    }
                    _ => None,
                }
            })
            .collect()
    };

    let recti_with_dir = |a: &DStarNode<(usize, Option<usize>)>| -> Vec<((usize, Option<usize>), f64)> {
        let (curr, prev) = a.node;
        let inner_result = rectilinear(&(curr, prev));
        return inner_result.into_iter()
            .filter_map(|((new, curr2), c)| -> Option<((usize, Option<usize>), f64)> { // TODO: replace with map
                 assert!(Some(curr) == curr2);
                 match prev {
                     Some(prev) => {
                         let (cx, cy) = ((curr / cells_y) as isize, (curr % cells_y) as isize);
                         let (px, py) = ((prev / cells_y) as isize, (prev % cells_y) as isize);
                         let (nx, ny) = ((new  / cells_y) as isize, (new  % cells_y) as isize);
                         let pc = (cx - px, cy - py);
                         let cn = (nx - cx, ny - cy);
                         if pc == cn {
                             return Some( ((new, Some(curr)), c) );
                         } else {
                             // Change in direction, TODO: Currently inactive as we have two options:
                             // either treat the cost as not desired length but desired resistance and estimate the resistance increase incurred by a turn
                             // or make the cost a struct consisting of length and turns with length reductions taking priority.
                             // TODO: Also give 45-degree turns in octilinear a lesser increase
                             return Some( ((new, Some(curr)), c + 0.0) );
                         }
                     },
                     None => { return Some( ((new, Some(curr)), c) ); }
                 }

            })
            .collect()
    };
    // Set successor function depending on input layout
    let successors: &dyn Fn(&DStarNode<(usize, Option<usize>)>) -> Vec<((usize, Option<usize>), f64)> = match input.layout {
        Layout::Rectilinear => &recti_with_dir, //& |a: &DStarNode<(usize, Option<usize>)>| -> Vec<((usize, Option<usize>), f64)> { return rectilinear(&a.node) },
        Layout::Octilinear => & |a: &DStarNode<(usize, Option<usize>)>| -> Vec<((usize, Option<usize>), f64)> { return octilinear(&a.node) },
    };


    let is_target = |n: &(usize, Option<usize>)| -> bool { n.0 == target_node_id };

    // Set euclidean distance as heuristic
    let heuristic: &dyn Fn(&(usize, Option<usize>)) -> f64 = match input.layout {
        Layout::Rectilinear => & |i: &(usize, Option<usize>)| -> f64 {
            // Manhatton distance
            let (nix, niy) = (i.0 / cells_y, i.0 % cells_y);
            let dx = nix.abs_diff(target_node_ix);
            let dy = niy.abs_diff(target_node_iy);
            (dx + dy) as f64
        },
        Layout::Octilinear => & |i: &(usize, Option<usize>)| -> f64 {
            // https://theory.stanford.edu/~amitp/GameProgramming/Heuristics.html#diagonal-distance
            // R is the rectilinear cost, D is the diagonal cost (chebyshev distance: R=D)
            let (R, D) = (1.0, f64::consts::SQRT_2);
            let (nix, niy) = (i.0 / cells_y, i.0 % cells_y);
            let dx = nix.abs_diff(target_node_ix) as f64;
            let dy = niy.abs_diff(target_node_iy) as f64;
            return R * f64::max(dx, dy) + (D - R) * f64::min(dx, dy);
            // === R * (dx + dy) + (D - 2.0 * R) * f64::min(dx, dy);
        },
        _ => & |i: &(usize, Option<usize>)| -> f64 {
            // Euclidean is a good fallback
            let (nix, niy) = (i.0 / cells_y, i.0 % cells_y);
            let dx = nix.abs_diff(target_node_ix);
            let dy = niy.abs_diff(target_node_iy);
            f64::hypot(dx as f64, dy as f64)
        }
    };

    return desired_star(
        if !nodes[start_node_id].blocked || (nodes[start_node_id].connection.is_some() && nodes[start_node_id].connection.unwrap() == c_id) {
            Vec::from([(start_node_id, None)])
        } else {
            Vec::new()
        },
        &heuristic,
        &successors,
        &is_target,
        None,
        if ignore_desired_length { None } else { get_desired_length(routing_connection) } //TODO: desired length as param instead of this bool?
    );
}

#[inline]
pub fn channel_length(channel: &Channel) -> f64 {
    channel.iter().zip(channel.iter().skip(1)).map(
        |([x1,y1], [x2,y2])| f64::hypot(x1 - x2, y1 - y2)
    ).sum::<f64>()
}

#[inline]
// Converts a length in internal/discrete board units to real length
pub fn scale_length(length: f64, cell_size: f64) -> f64 {
    length * cell_size
}

#[inline]
pub fn has_desired_length(c: &RoutingConnection) -> bool {
    match &c {
        RoutingConnection::PortToPort(port_to_port) => port_to_port.desired_length.is_some(),
        RoutingConnection::StarBranch(star_branch) => false
    }
}

#[inline]
pub fn get_desired_length(c: &RoutingConnection) -> Option<f64> {
    match &c {
        RoutingConnection::PortToPort(port_to_port) => port_to_port.desired_length,
        RoutingConnection::StarBranch(star_branch) => None
    }
}

#[inline]
pub fn rem_desired_length(c: &mut RoutingConnection) {
    match c {
        RoutingConnection::PortToPort(ref mut port_to_port) => { port_to_port.desired_length = None; }
        RoutingConnection::StarBranch(star_branch) => {}
    }
}

#[inline]
fn block_cells(path: &VecDeque<(usize, Option<usize>)>, nodes: &mut [GridNode]) {
    // Block the cells of the resulting path so that no subsequent routings can interfere with it.
    for n in path.into_iter() {
        nodes[n.0].blocked = true;
    }
}

#[inline]
fn block_cells_wide(path: &VecDeque<(usize, Option<usize>)>, nodes: &mut [GridNode], cells_x: usize, cells_y: usize, radius: usize) {
    // Block the cells of the resulting path so that no subsequent routings can interfere with it.
    for n in path.into_iter() {
        let (n0ix, n0iy) = (n.0 / cells_y , n.0 % cells_y);
        for ox in n0ix.saturating_sub(radius)..=usize::min(n0ix+radius,cells_x-1) {
        for oy in n0iy.saturating_sub(radius)..=usize::min(n0iy+radius,cells_y-1) {
            nodes[cells_y*ox + oy].blocked = true;
        }}
    }
}

#[inline]
fn add_path_to_cost_map_old(path: &VecDeque<(usize, Option<usize>)>, cost_map: &mut [f64], cells_x: usize, cells_y: usize, radius: f64) {
    for n in path.into_iter() {
        let (n0ix, n0iy) = (n.0 / cells_y , n.0 % cells_y);
        for ox in 0..cells_x { for oy in 0..cells_y {
            let distance = f64::hypot(ox as f64 - n0ix as f64, oy as f64 - n0iy as f64);
            cost_map[cells_y*ox + oy] += f64::max(radius - distance, 0.0); // TODO: refine this/rename radius
        }}
    }
}

#[inline]
fn add_path_to_cost_map(
    path: &VecDeque<(usize, Option<usize>)>,
    cost_map: &mut [f64],
    cells_x: usize, cells_y: usize,
    radius: f64,
) {
    // 1. Pre-extract path coordinates to avoid recalculating them in the inner loop
    let path_coords: Vec<(f64, f64)> = path
        .iter()
        .map(|n| {
            let x = (n.0 / cells_y) as f64;
            let y = (n.0 % cells_y) as f64;
            (x, y)
        })
        .collect();

    // 2. Iterate through every cell in the grid
    for ox in 0..cells_x {
        for oy in 0..cells_y {
            let idx = cells_y * ox + oy;

            // 3. Find the minimum distance from this cell to any point on the path
            let min_distance = path_coords
                .iter()
                .map(|&(nx, ny)| f64::hypot(ox as f64 - nx, oy as f64 - ny))
                .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
                .unwrap_or(f64::INFINITY);

            // 4. Calculate cost based on the nearest distance (e.g., linear falloff)
            cost_map[idx] = f64::max(radius - min_distance, 0.0);
        }
    }
}

#[inline]
fn to_channel(path: &VecDeque<(usize, Option<usize>)>, cells_y: usize, cell_offset_x: f64, cell_offset_y: f64, cell_size: f64) -> Channel {
    path.iter()
        .map(|n| {
            let (n0ix, n0iy) = (n.0 / cells_y, n.0 % cells_y);
            [cell_offset_x + n0ix as f64 * cell_size, cell_offset_y + n0iy as f64 * cell_size]
        })
        .collect::<Channel>()
}

#[inline]
fn add_to_output(routing_connection: &RoutingConnection, channel: Channel, output_connections: &mut Vec::<BoardRouterOutputConnection>) {
    match &routing_connection {
        RoutingConnection::PortToPort(port_to_port) => {
            output_connections.push((port_to_port.connection, Vec::from([channel])));
        }
        RoutingConnection::StarBranch(star_branch) => {
            let output_connection_option = output_connections
                .iter_mut()
                .find(|o| o.0 == star_branch.connection);
            if let Some(output_connection) = output_connection_option {
                output_connection.1.push(channel);
            } else {
                output_connections.push((star_branch.connection, Vec::from([channel])));
            }
        }
    }
}
