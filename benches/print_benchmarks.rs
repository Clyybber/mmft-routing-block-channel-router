use std::{
    fs::{self},
    path::{Path, PathBuf},
};

use clap::Parser;
use mmft_board_router::{
    board_router::{route_with_method, BoardRouterOutputError},
    dxf::{generate_svg, GenerateSVGInput, GenerateSVGOutput},
    utils::read_input_from_file,
};
use walkdir::WalkDir;

const DIR: &str = "./benches/cases/Contrastive";

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    file: Option<String>,
}

fn main() {
    let args = Args::parse();

    match args.file {
        Some(file_name) => print_benchmark_for_file(file_name.as_str()),
        None => {
            for entry in WalkDir::new(DIR).into_iter().filter_map(|e| e.ok()) {
                if entry.path().is_file()
                    && entry
                        .path()
                        .extension()
                        .unwrap()
                        .eq_ignore_ascii_case("json")
                {
                    print_benchmark_for_file(entry.path().to_str().unwrap());
                }
            }
        }
    }
}
use mmft_board_router::board_router::RouteMethod;
fn print_benchmark_for_file(file_name: &str) {
    let file = Path::new(&file_name);
    let input = match read_input_from_file(file) {
        Ok(r) => r,
        Err(e) => {println!("{:?}", e); return},
    };
    for method in &[RouteMethod::SortByBeeline, RouteMethod::SortByShortestRoute, RouteMethod::ReSortByShortestRoute] {
        println!("{:?}", method);
        let result = route_with_method(&input, method);
        let connections = match result {
            Ok(r) => r,
            Err(BoardRouterOutputError::PartialResult(r)) => {println!("partial"); r},
            _ => panic!("No result"),
        };
        let GenerateSVGOutput(svg) = generate_svg(GenerateSVGInput {
            connections,
            board_width: input.board_width,
            board_height: input.board_height,
            channel_width: input.channel_width,
            channel_cap: mmft_board_router::dxf::ChannelCap::Butt,
            port_diameter: Some(input.port_diameter)
        });
        let mut svg_file_name = PathBuf::from(file);
        svg_file_name.set_file_name(format!(
            "{}_{}.svg",
            file.file_stem().unwrap().to_str().unwrap(),
            format!("{:?}", method)
        ));
        svg_file_name.set_extension("svg");
        fs::write(svg_file_name, svg).expect("Could not write SVG to file");
    }
}
