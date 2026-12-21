//! Canonical CA identity is independent of nested representations and references.
//! Allele Registry v0.08.07 pp. 5–7: <https://calculator.clinicalgenome.org/redmine/attachments/download/264/AlleleRegistry_0.8.7_api.pdf>
//! Every coordinate tuple belongs to one complete definition; never retain a subset as a simpler allele.
use crate::raw::Field;
use biodata::{Text, VariantId};
use biomcp_fetch::{BadReply, Reply};
use serde::Deserialize;
#[derive(Deserialize)]
pub(super) struct Allele {
    #[serde(rename = "@id")]
    pub id: Option<Field<Text>>,
    #[serde(rename = "type")]
    pub allele_type: Option<Field<Text>>,
    #[serde(rename = "aminoAcidAlleles")]
    pub proteins: Option<Field<Vec<Field<Protein>>>>,
    #[serde(rename = "errorType")]
    pub error_type: Option<Text>,
    #[serde(rename = "actualAllele")]
    pub actual_allele: Option<Field<Text>>,
    #[serde(rename = "description")]
    pub error_description: Option<Field<biodata::SourceText>>,
    pub message: Option<Field<biodata::SourceText>>,
    #[serde(rename = "genomicAlleles")]
    pub genomic: Option<Field<Vec<Field<Genomic>>>>,
    #[serde(rename = "transcriptAlleles")]
    pub transcripts: Option<Field<Vec<Field<Transcript>>>>,
    #[serde(rename = "externalRecords")]
    pub external: Option<Field<External>>,
}
#[derive(Deserialize)]
pub(super) struct Protein {
    #[serde(rename = "matchingRegisteredTranscripts")]
    pub matches: Option<Field<Vec<Field<RegisteredTranscript>>>>,
}
#[derive(Deserialize)]
pub(super) struct RegisteredTranscript {
    #[serde(rename = "@id")]
    pub id: Option<Field<Text>>,
}
#[derive(Deserialize)]
pub(super) struct External {
    #[serde(rename = "gnomAD_4")]
    pub gnomad: Option<Field<Vec<Field<Gnomad>>>>,
    #[serde(rename = "dbSNP")]
    pub rs: Option<Field<Vec<Field<Rs>>>>,
    #[serde(rename = "ClinVarVariations")]
    pub clinvar: Option<Field<Vec<Field<Clinvar>>>>,
}
#[derive(Deserialize)]
pub(super) struct Gnomad {
    pub id: Field<Text>,
}
#[derive(Deserialize)]
pub(super) struct Rs {
    pub rs: u64,
}
#[derive(Deserialize)]
pub(super) struct Clinvar {
    #[serde(rename = "variationId")]
    pub id: u64,
}
#[derive(Deserialize)]
pub(super) struct Genomic {
    pub chromosome: Option<crate::raw::Field<Text>>,
    #[serde(rename = "referenceGenome")]
    pub assembly: Option<crate::raw::Field<Text>>,
    pub hgvs: Option<Field<Vec<Field<Text>>>>,
    pub coordinates: Option<Field<Vec<Coordinate>>>,
}
#[derive(Deserialize)]
pub(super) struct Coordinate {
    pub start: u32,
    pub end: u32,
    #[serde(rename = "referenceAllele")]
    pub reference: String,
    pub allele: String,
}
impl Reply for Allele {
    fn check_status(&self, status: u16) -> Result<(), BadReply> {
        if (200..300).contains(&status)
            || matches!(status, 400 | 422) && self.error_type.is_some()
            || status == 500 && self.unknown_reference().is_some()
        {
            Ok(())
        } else {
            Err(BadReply)
        }
    }
    fn check(&self) -> Result<(), BadReply> {
        if let Some(code) = &self.error_type {
            return if self.id.is_none()
                && code.as_str().len() <= 128
                && code
                    .as_str()
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            {
                Ok(())
            } else {
                Err(BadReply)
            };
        }

        if self
            .genomic
            .as_ref()
            .and_then(Field::as_ref)
            .is_some_and(|rows| rows.len() > 1000)
        {
            return Err(BadReply);
        }
        Ok(())
    }
}

#[derive(Deserialize)]
pub(super) struct Transcript {
    #[serde(rename = "MANE")]
    pub mane: Option<Field<Mane>>,
}
#[derive(Deserialize)]
pub(super) struct Mane {
    pub nucleotide: Option<Field<ManeForms>>,
    pub protein: Option<Field<ManeForms>>,
}
#[derive(Deserialize)]
pub(super) struct ManeForms {
    #[serde(rename = "Ensembl")]
    pub ensembl: Option<Field<Hgvs>>,
    #[serde(rename = "RefSeq")]
    pub refseq: Option<Field<Hgvs>>,
}
#[derive(Deserialize)]
pub(super) struct Hgvs {
    pub hgvs: Field<Text>,
}

impl Allele {
    /// CAR reports an unknown reference accession as HTTP 500 `InternalServerError`
    /// with an `"Unknown reference: ..."` message.
    pub(super) fn unknown_reference(&self) -> Option<&str> {
        (self.error_type.as_ref().map(Text::as_str) == Some("InternalServerError"))
            .then(|| self.message.as_ref().and_then(Field::as_ref))
            .flatten()
            .map(biodata::SourceText::as_str)
            .filter(|message| message.starts_with("Unknown reference:"))
    }

    pub(super) fn identity(
        &self,
        expected: Option<&str>,
    ) -> Result<(Text, Text, VariantId), BadReply> {
        let url = self.id.as_ref().and_then(Field::as_ref).ok_or(BadReply)?;
        let (key, id) = allele_id(url)?;
        if !matches!(id, VariantId::Ca(_)) || expected.is_some_and(|expected| expected != key) {
            return Err(BadReply);
        }
        Ok((url.clone(), Text::new(key).map_err(|_| BadReply)?, id))
    }

    pub(super) fn protein_identity(&self) -> Result<(Text, Text), BadReply> {
        let url = self.id.as_ref().and_then(Field::as_ref).ok_or(BadReply)?;
        let allele_type = self
            .allele_type
            .as_ref()
            .and_then(Field::as_ref)
            .ok_or(BadReply)?;
        let key = allele_key(url)?;
        let digits = key.strip_prefix("PA").ok_or(BadReply)?;
        // The registry pads PA IDs, while the shared PA type displays them unpadded.
        let id: biodata::PaId = format!("PA{}", digits.trim_start_matches('0'))
            .parse()
            .map_err(|_| BadReply)?;
        if (key != id.to_string() && key != format!("PA{:06}", id.get()))
            || allele_type.as_str() != "amino-acid"
        {
            return Err(BadReply);
        }
        Ok((Text::new(key).map_err(|_| BadReply)?, allele_type.clone()))
    }
}

pub(super) fn allele_id(url: &Text) -> Result<(&str, VariantId), BadReply> {
    let key = allele_key(url)?;
    Ok((key, key.parse().map_err(|_| BadReply)?))
}

fn allele_key(url: &Text) -> Result<&str, BadReply> {
    url.as_str()
        .strip_prefix("http://reg.genome.network/allele/")
        .ok_or(BadReply)
}

/// Registry alleles found by one external-record query; an empty list is a real absence.
#[derive(Deserialize)]
#[serde(transparent)]
pub(super) struct Alleles(pub Vec<Allele>);
impl Reply for Alleles {
    fn check(&self) -> Result<(), BadReply> {
        // An external record names a few alleles at most; refuse an unbounded list.
        if self.0.len() > 20 || self.0.iter().any(|allele| allele.error_type.is_some()) {
            return Err(BadReply);
        }
        self.0.iter().try_for_each(Reply::check)
    }
}
