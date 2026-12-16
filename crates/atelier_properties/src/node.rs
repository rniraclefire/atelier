use r_engine::{NameId, Str};

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Node {
    Category(String),
    Property(NameId),

    AttributeHeader,
    Attribute(Str),
}
