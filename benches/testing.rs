use std::{fs, path::Path};

use mmft_board_router::{board_router::route, utils::read_input_from_file};
use mmft_board_router::board_router::*;
use mmft_board_router::board_router::Layout::*;
fn main() {
    let input = RouteInput { channel_width: 0.4,
        channel_spacing: 0.4,
        layout: Rectilinear,
        board_width: 30.0,
        board_height: 15.0,
        pitch: 1.5,
        pitch_offset_x: 3.0,
        pitch_offset_y: 3.0,
        port_diameter: 0.7,
        max_ports: 5000,
        connections: [
            RouteInputConnection { id: 0,
                ports: [(0 as usize, 0 as usize),
                        (2, 1)].to_vec(),
                branch_port: None,
                desired_length: Some(7.0)
            }
        ].to_vec()
    };
    route(&input).expect("No solution found");
}

