use clap::{Parser, ValueEnum};
use hypergraph::Hypergraph;
use hypergraph::partition::Partition;
use hypergraph_formats::hmetis::FromStringHMETIS;
use mimalloc::MiMalloc;
use std::fmt::{Display, Formatter};
use std::path::PathBuf;
use std::str::FromStr;
use std::{fs, io};

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

#[derive(Parser)]
struct Args {
    /// File containing the hypergraph in the hMETIS format.
    #[arg(short = 'g', long)]
    hypergraph: PathBuf,

    /// File containing the partition.
    #[arg(short, long)]
    partition: PathBuf,

    #[arg(short, long, default_value_t = OutputFormat::Normal)]
    output: OutputFormat,
}

#[derive(ValueEnum, Clone, Copy)]
enum OutputFormat {
    Normal,
    Csv,
}

impl Display for OutputFormat {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            OutputFormat::Normal => write!(f, "normal"),
            OutputFormat::Csv => write!(f, "csv"),
        }
    }
}

fn main() -> io::Result<()> {
    let args = Args::parse();

    let hypergraph_input = fs::read_to_string(args.hypergraph)?;
    let graph = hypergraph_formats::Hypergraph::from_string_hmetis(&hypergraph_input).unwrap();
    let hypergraph: Hypergraph<f64> = Hypergraph::from(graph);

    let partition = Partition::from_str(&fs::read_to_string(args.partition)?).unwrap();

    let cut_weight = partition.cut_weight(&hypergraph);

    println!("cut weight: {}", cut_weight);

    Ok(())
}
