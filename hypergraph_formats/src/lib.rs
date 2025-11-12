//! This crate implements formats for parsing and serializing a hypergraph.
//!
//! Each component implements `ToString<format>` and `FromString<format>` to serialize and parse it.
use nom::Parser;
mod format;
mod header;
mod hypergraph;

/// The hypergraph format as specified by [hMETIS](https://course.ece.cmu.edu/~ee760/760docs/hMetisManual.pdf).
pub mod hmetis;

/// The hypergraph format as specified by [PaToH](https://faculty.cc.gatech.edu/~umit/PaToH/manual.pdf).
pub mod patoh;

pub use format::Format;
pub use header::Header;
pub use hypergraph::{Hypergraph, Net, NetIndex, Pin, VertexIndex, Weight};
use nom::bytes::complete::take_while;
use nom::combinator::map_res;
use nom::{AsChar, IResult};
use std::str::FromStr;

trait Parsable {
    fn parse(input: &str) -> IResult<&str, Self>
    where
        Self: Sized;
}

impl Parsable for usize {
    fn parse(input: &str) -> IResult<&str, Self> {
        map_res(take_while(char::is_dec_digit), usize::from_str).parse(input)
    }
}
