use clap::Parser;
use hypergraph::Hypergraph;
use hypergraph_formats::hmetis::FromStringHMETIS;
use mimalloc::MiMalloc;
use partitioner::partition_fm;
use std::path::PathBuf;
use std::{fs, io};

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

#[derive(Parser)]
struct Args {
    /// Where to read the hMETIS hypergraph from.
    #[arg(short, long)]
    input: PathBuf,

    /// Where to write the partition to.
    #[arg(short, long)]
    output: PathBuf,
}

fn main() -> io::Result<()> {
    let args = Args::parse();
    let input = fs::read_to_string(args.input)?;
    let graph = hypergraph_formats::Hypergraph::from_string_hmetis(&input).unwrap();
    let hypergraph: Hypergraph<f64> = Hypergraph::from(graph);
    let partition = partition_fm(&hypergraph);

    let output = partition
        .iter()
        .map(|block| format!("{block}\n"))
        .collect::<String>();

    fs::write(args.output, output)
}
