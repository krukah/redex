use rules::*;

use crate::*;

/// A redex matched against its rule: the schema and the pieces its variables bound.
pub(crate) struct Match {
    schema: Schema,
    pieces: Vec<Piece>,
}

impl Match {
    pub(crate) fn new(schema: Schema, pieces: Vec<Piece>) -> Self {
        Self { schema, pieces }
    }

    pub(crate) fn schema(&self) -> &Schema {
        &self.schema
    }

    pub(crate) fn pieces(&self) -> &[Piece] {
        &self.pieces
    }
}
