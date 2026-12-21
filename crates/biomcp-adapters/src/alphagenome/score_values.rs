//! Map one complete scorer group's native tensor into BioData values in publisher row-major order.
//! BioMCP's paged scoring section and the public conversion share this mapping.
use super::ScoreGroup;
use biodata::{AlphaGenomeScalar, AlphaGenomeValue};
use biomcp_decode::BadReply;

impl ScoreGroup {
    /// Native tensor dimensions: planes, gene rows and tracks.
    pub fn dimensions(&self) -> Result<[u32; 3], BadReply> {
        let shape = self
            .tensor
            .shape()
            .iter()
            .copied()
            .map(u32::try_from)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| BadReply)?;
        shape.try_into().map_err(|_| BadReply)
    }
    /// Count of native float32 scalars, including those whose metadata was refused.
    pub fn scalars(&self) -> usize {
        self.tensor.bytes().len() / 4
    }
    /// Values at native positions `offset..offset + limit`, in row-major order. A position whose
    /// track or gene metadata was refused consumes its place and yields no value.
    pub fn values(&self, offset: usize, limit: usize) -> Result<Vec<AlphaGenomeValue>, BadReply> {
        let shape = self.dimensions()?;
        Ok(self
            .tensor
            .bytes()
            .chunks_exact(4)
            .enumerate()
            .skip(offset)
            .take(limit)
            .map(|(index, bytes)| value(self, shape, index, bytes))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .collect())
    }
}
fn value(
    group: &ScoreGroup,
    shape: [u32; 3],
    index: usize,
    bytes: &[u8],
) -> Result<Option<AlphaGenomeValue>, BadReply> {
    let tracks = shape[2] as usize;
    let genes = shape[1] as usize;
    if tracks == 0 || genes == 0 {
        return Err(BadReply);
    }
    let plane = index / tracks / genes;
    let row = index / tracks % genes;
    let track = index % tracks;
    let Some(track_metadata) = group.tracks.get(track).ok_or(BadReply)?.clone() else {
        return Ok(None);
    };
    let gene = if group.genes.is_empty() {
        None
    } else {
        let Some(gene) = group.genes.get(row).ok_or(BadReply)?.clone() else {
            return Ok(None);
        };
        Some(gene)
    };
    Ok(Some({
        let mut record = AlphaGenomeValue::new(
            [plane as u32, row as u32, track as u32],
            AlphaGenomeScalar::from_float32(f32::from_le_bytes(
                bytes.try_into().map_err(|_| BadReply)?,
            ))
            .map_err(|_| BadReply)?,
            track_metadata,
        );
        record.gene = gene;
        record
    }))
}
