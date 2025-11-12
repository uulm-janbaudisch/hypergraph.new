use crate::{Format, Header, Hypergraph};

mod format;
mod header;
mod hypergraph;

/// Enables a structure to be serialized into the PaToH hypergraph format.
///
/// Only used for internally combining multiple serializers.
/// From the outside, `ToStringPATOH` is used.
trait SerializePATOH {
    /// Serializes this structure into the PaToH hypergraph format.
    fn serialize_patoh(&self, output: &mut String);
}

/// Enables a structure to be serialized into the PaToH hypergraph format.
pub trait ToStringPATOH {
    /// Serializes this structure into the PaToH hypergraph format.
    fn to_string_patoh(&self) -> String;
}

macro_rules! impl_to_string {
    ($struct:ident) => {
        impl ToStringPATOH for $struct {
            fn to_string_patoh(&self) -> String {
                let mut buffer = String::new();
                self.serialize_patoh(&mut buffer);
                buffer
            }
        }
    };
}

impl_to_string!(Format);
impl_to_string!(Hypergraph);
impl_to_string!(Header);
