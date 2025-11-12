use clap::{Parser, ValueEnum};
use dimacs::{Instance, parse_dimacs};
use hypergraph_formats::hmetis::ToStringHMETIS;
use hypergraph_formats::patoh::ToStringPATOH;
use hypergraph_formats::{Format, Header, Hypergraph};
use mimalloc::MiMalloc;
use std::path::PathBuf;
use std::{fs, io};

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

#[derive(Parser)]
struct Args {
    /// Where to read the DIMACS CNF from.
    #[arg(short, long)]
    input: PathBuf,

    /// Where to write the hypergraph to.
    #[arg(short, long)]
    output: PathBuf,

    /// Which hypergraph representation to generate.
    #[arg(short, long)]
    r#type: Type,
}

#[derive(Clone, Copy, ValueEnum)]
enum Type {
    Hmetis,
    Patoh,
}

fn main() -> io::Result<()> {
    let args = Args::parse();
    let input = fs::read_to_string(args.input)?;

    match parse_dimacs(&input) {
        Ok(Instance::Cnf { num_vars, clauses }) => {
            let hypergraph = Hypergraph {
                header: Header {
                    num_nets: clauses.len(),
                    num_vertices: num_vars as usize,
                    format: Format::Unweighted,
                    one_indexed: true,
                },
                nets: clauses
                    .into_iter()
                    .map(|clause| {
                        clause
                            .lits()
                            .iter()
                            .map(|literal| literal.var().0 as usize)
                            .collect()
                    })
                    .collect(),
                vertex_weights: Vec::new(),
                net_weights: Vec::new(),
            };

            let output = match args.r#type {
                Type::Hmetis => hypergraph.to_string_hmetis(),
                Type::Patoh => hypergraph.to_string_patoh(),
            };

            fs::write(args.output, output)
        }
        _ => Err(io::Error::from(io::ErrorKind::InvalidData)),
    }
}
